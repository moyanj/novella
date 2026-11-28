//! 类型系统解析（对应文法 `typeExpression` 及其派生规则）。
//!
//! 归属 [`Parser`] 的 `impl` 块：类型表达式与表达式互相递归
//! （`statementBlock` 内的表达式 ↔ 函数类型的返回类型、lambda 的返回注解），
//! 拆成独立 `impl` 只为让文件按主题分段。
//!
//! 文法事实与取舍：
//! - `predefinedType` 只有 `null` 是独立 token，其余类型名（`int` / `uint8` / ...）
//!   在词法层都是普通标识符，因此这里一律产出 [`TypeExpr::Reference`]，
//!   由语义分析按名字归类到 [`PredefinedType`]；
//! - `arrowFunctionType`（`<T>(T) -> T`）与 `functionType`（`func (a: int) -> int`）
//!   合并为同一个 [`TypeExpr::Function`]；
//! - 联合类型折叠为扁平的 [`TypeExpr::Union`]，不保留二元嵌套；
//! - 类型位的箭头唯一是 `->`：`=>` 不是类型语法，遇到即报诊断并按 `->` 恢复
//!   （仅 lambda 返回注解 / match 类型模式等「类型之后紧跟外层 `=>`」的位置例外，
//!   由 [`Parser::allow_arrow_after_type`] 标记）。

use novella_ast::{
    program::AssociatedTypeMember,
    types::{AssociatedTypeBinding, FunctionType, Param, TypeExpr, TypeParameter},
};
use novella_core::{
    Span,
    token::{Token, TokenKind},
};

use crate::Parser;

impl Parser {
    /// 解析类型表达式（对应文法 `typeExpression`）。
    ///
    /// 递归入口之一：与 [`Parser::parse_expression`] 一样经 [`Parser::guarded`]
    /// 扩展分段栈，保证深层嵌套括号类型可正常解析（审计 A-04）。
    pub(crate) fn parse_type_expr(&mut self) -> Option<TypeExpr> {
        self.guarded(|p| p.parse_type_union())?
    }

    /// 解析联合类型（`typeExpression` 的顶层结构）。
    ///
    /// 解析到顶层 `|` 后折叠为扁平联合；`->` 之后的返回类型重新进入
    /// [`Parser::parse_type_expr`]，故箭头函数类型的结合方向由语法结构
    /// （`->` 右侧递归）自然保证。
    fn parse_type_union(&mut self) -> Option<TypeExpr> {
        let first = self.parse_type_arrow_or_primary()?;
        let mut types = vec![first];
        while self.eat(TokenKind::BitOr).is_some() {
            // `A | B`：右侧继续按箭头 / 主类型解析（联合不参与 `->` 的结合）
            match self.parse_type_arrow_or_primary() {
                Some(ty) => types.push(ty),
                None => break,
            }
        }
        if types.len() == 1 {
            return types.pop();
        }
        let start = types.first().map(|ty| ty.span().start).unwrap_or(0);
        let end = types.last().map(|ty| ty.span().end).unwrap_or(start);
        Some(TypeExpr::Union {
            types,
            span: Span { start, end },
        })
    }

    /// 解析一个「带返回箭头」的类型或主类型（`typeExpression` 的非 `|` 部分）。
    ///
    /// 箭头形态只认 `->`；`=>` 不是类型语法（E-03），在类型位遇到即报诊断
    /// 并按 `->` 恢复，除非当前位置允许类型后紧跟外层 `=>`（lambda 返回注解、
    /// match 类型模式）。
    fn parse_type_arrow_or_primary(&mut self) -> Option<TypeExpr> {
        // 形态 ①：泛型参数开头的箭头函数类型 `<T>(T) -> T`
        if self.check(TokenKind::LessThan) {
            let type_parameters = self.parse_type_parameters();
            let (params, params_span) = self.parse_function_type_params()?;
            self.expect_type_arrow()?;
            let return_type = self.parse_type_expr()?;
            let start = type_parameters
                .first()
                .map(|p| p.span.start)
                .unwrap_or(params_span.start);
            let end = return_type.span().end;
            return Some(TypeExpr::Function(FunctionType {
                is_unsafe: false,
                type_parameters,
                params,
                return_type: Some(Box::new(return_type)),
                span: Span { start, end },
            }));
        }
        // 形态 ②：`func (a: int) -> int`
        if self.check(TokenKind::Func) || self.check(TokenKind::Unsafe) {
            return self.parse_function_type();
        }
        // 形态 ③：括号开头。`(T, U) -> V` 是箭头函数类型，`(T, U)` 是元组类型，
        // `(T)` 是括号分组；分组 / 元组同样参与 `[]` / `*` 后缀（B-02）。
        if self.check(TokenKind::OpenParen) {
            let (elements, trailing_comma, paren_span) = self.parse_paren_type_list()?;
            if self.eat(TokenKind::ReturnArrow).is_some() {
                return self.finish_arrow_function_type(elements, paren_span);
            }
            // `=>` 不是类型语法：lambda 返回注解 / match 类型模式之外的类型位
            // 遇到即报诊断并按 `->` 恢复（E-03）
            if self.check(TokenKind::Arrow)
                && !self.allow_arrow_after_type
                && !self.at_match_pattern_boundary()
            {
                self.error_here("类型位不支持 `=>`，类型箭头应为 `->`");
                self.advance();
                return self.finish_arrow_function_type(elements, paren_span);
            }
            // 非函数形态：括号分组 / 元组（E-07：元组至少两个元素，
            // 单元素 `(T)` 视为分组，`()` / `(T,)` 报诊断）
            let base = match elements.len() {
                0 => {
                    self.error_here("空元组 `()` 不是合法类型（元组至少需要两个元素）");
                    TypeExpr::Tuple {
                        elements,
                        span: paren_span,
                    }
                }
                1 if !trailing_comma => {
                    // 括号分组：`(A | B)` —— 括号本身不进 AST（TypeExpr 无分组节点）
                    let mut elements = elements;
                    elements.pop().expect("len 已判定为 1")
                }
                1 => {
                    self.error_here("单元素元组 `(T,)` 不受支持（元组至少需要两个元素）");
                    TypeExpr::Tuple {
                        elements,
                        span: paren_span,
                    }
                }
                _ => TypeExpr::Tuple {
                    elements,
                    span: paren_span,
                },
            };
            return Some(self.parse_type_suffixes(base));
        }
        self.parse_primary_type()
    }

    /// 把 `(T, U)` 参数列表升格为箭头函数类型：解析 `->` 之后的返回类型并收口。
    ///
    /// 前置：参数列表已解析、箭头（`->` 或按 `->` 恢复的 `=>`）已消费。
    fn finish_arrow_function_type(
        &mut self,
        elements: Vec<TypeExpr>,
        paren_span: Span,
    ) -> Option<TypeExpr> {
        let params = elements
            .iter()
            .map(|ty| Param {
                name: String::new(),
                ty: Some(ty.clone()),
                default: None,
                span: ty.span(),
            })
            .collect();
        let return_type = self.parse_type_expr()?;
        let end = return_type.span().end;
        Some(TypeExpr::Function(FunctionType {
            is_unsafe: false,
            type_parameters: vec![],
            params,
            return_type: Some(Box::new(return_type)),
            span: Span {
                start: paren_span.start,
                end,
            },
        }))
    }

    /// 消费类型位的返回箭头 `->`；遇到 `=>` 时报诊断并按 `->` 恢复（E-03）。
    fn expect_type_arrow(&mut self) -> Option<novella_core::token::Token> {
        if self.check(TokenKind::Arrow) {
            self.error_here("类型位不支持 `=>`，类型箭头应为 `->`");
            return self.advance();
        }
        self.expect(TokenKind::ReturnArrow)
    }

    /// 解析 `func (参数列表) -> 返回类型`（对应文法 `functionType`）。
    fn parse_function_type(&mut self) -> Option<TypeExpr> {
        let unsafe_token = self.eat(TokenKind::Unsafe);
        let keyword = self.expect(TokenKind::Func)?;
        let start = unsafe_token.as_ref().unwrap_or(&keyword).span.start;
        let is_unsafe = unsafe_token.is_some();
        let type_parameters = if self.check(TokenKind::LessThan) {
            self.parse_type_parameters()
        } else {
            vec![]
        };
        let (params, _) = self.parse_function_type_params()?;
        self.expect_type_arrow()?;
        let return_type = self.parse_type_expr()?;
        let end = return_type.span().end;
        Some(TypeExpr::Function(FunctionType {
            is_unsafe,
            type_parameters,
            params,
            return_type: Some(Box::new(return_type)),
            span: Span { start, end },
        }))
    }

    /// 解析箭头函数类型的参数列表：`(T, U)`，元素是类型而非具名参数。
    ///
    /// 若括号内出现 `名字: 类型` 形态（即文法 `parameterList`），转交
    /// [`Parser::parse_typed_params`]，让 `(a: int) -> int` 也能成立。
    fn parse_function_type_params(&mut self) -> Option<(Vec<Param>, Span)> {
        if self.looks_like_typed_params() {
            return self.parse_typed_params();
        }
        let (types, _, span) = self.parse_paren_type_list()?;
        let params = types
            .into_iter()
            .map(|ty| Param {
                name: String::new(),
                ty: Some(ty.clone()),
                default: None,
                span: ty.span(),
            })
            .collect();
        Some((params, span))
    }

    /// 前瞻判断 `(` 内是否为 `名字: 类型` 形式的具名参数列表。
    fn looks_like_typed_params(&self) -> bool {
        // `(` identifier `:` —— 只看前两个 token，足以区分 `(a: int)` 与 `(int, float)`
        self.check(TokenKind::OpenParen)
            && self.check_n(TokenKind::Identifier, 1)
            && self.check_n(TokenKind::Colon, 2)
    }

    /// 解析括号类型列表 `(T, U)`（文法 `'(' typeList? ')'`），
    /// 返回元素、是否有尾随逗号与整对括号的区间。
    fn parse_paren_type_list(&mut self) -> Option<(Vec<TypeExpr>, bool, Span)> {
        let open = self.expect(TokenKind::OpenParen)?;
        let start = open.span.start;
        let mut elements = vec![];
        let mut trailing_comma = false;
        if !self.check(TokenKind::CloseParen) {
            loop {
                elements.push(self.parse_type_expr()?);
                if self.eat(TokenKind::Comma).is_none() {
                    break;
                }
                // 记录尾随逗号 `(int,)`，供调用方区分单元素元组与括号分组（E-07）
                if self.check(TokenKind::CloseParen) {
                    trailing_comma = true;
                    break;
                }
            }
        }
        let close = self.expect(TokenKind::CloseParen)?;
        Some((
            elements,
            trailing_comma,
            Span {
                start,
                end: close.span.end,
            },
        ))
    }

    /// 解析主类型（对应文法 `primaryType`）：`null` / 类型引用 / 动态 trait 类型，
    /// 并处理 `[]` 与 `*` 后缀。后缀可叠加（`int*[]`、`int**`）。
    fn parse_primary_type(&mut self) -> Option<TypeExpr> {
        let ty = match self.peek().map(|token| token.kind) {
            Some(TokenKind::Null) => {
                let token = self.advance()?;
                TypeExpr::Predefined {
                    ty: novella_ast::types::PredefinedType::Null,
                    span: token.span,
                }
            }
            Some(TokenKind::Identifier)
                if self.peek().is_some_and(|token| token.slice == "dyn")
                    && self.check_n(TokenKind::Identifier, 1) =>
            {
                self.parse_dynamic_type()?
            }
            Some(TokenKind::Identifier) => self.parse_type_reference(false)?,
            _ => {
                self.error_here("此处应为类型表达式");
                return None;
            }
        };
        Some(self.parse_type_suffixes(ty))
    }

    /// 解析类型后缀 `[N]`、`[]` 与 `*`，从左到右构造类型。
    ///
    /// 主类型与括号分组 / 元组共用此后缀循环（B-02）。
    fn parse_type_suffixes(&mut self, mut ty: TypeExpr) -> TypeExpr {
        loop {
            let start = ty.span().start;
            if self.eat(TokenKind::OpenBracket).is_some() {
                let length = if self.check(TokenKind::CloseBracket) {
                    None
                } else {
                    let Some(token) = self.expect(TokenKind::DecimalLiteral) else {
                        break;
                    };
                    match token.slice.replace('_', "").parse::<u32>() {
                        Ok(length) => Some(length),
                        Err(_) => {
                            self.error_here("数组长度必须是 u32 范围内的十进制整数");
                            break;
                        }
                    }
                };
                let Some(close) = self.expect(TokenKind::CloseBracket) else {
                    break;
                };
                ty = TypeExpr::Array {
                    element: Box::new(ty),
                    length,
                    span: Span {
                        start,
                        end: close.span.end,
                    },
                };
                continue;
            }
            if let Some(star) = self.eat(TokenKind::Multiply) {
                ty = TypeExpr::Pointer {
                    element: Box::new(ty),
                    span: Span {
                        start,
                        end: star.span.end,
                    },
                };
                continue;
            }
            break;
        }
        ty
    }

    /// 解析 `Foo` / `mod.Foo<T>`（对应文法 `typeReference`）。
    fn parse_type_reference(&mut self, associated_definition: bool) -> Option<TypeExpr> {
        let (qualifier, name, start) = self.parse_reference_path(associated_definition)?;
        let mut generic_args = vec![];
        let mut end = name.span.end;
        if self.eat(TokenKind::LessThan).is_some() {
            loop {
                generic_args.push(self.parse_type_expr()?);
                if self.eat(TokenKind::Comma).is_none() {
                    break;
                }
            }
            end = self.expect_angle_close()?.span.end;
        }
        Some(TypeExpr::Reference {
            qualifier,
            name: name.slice,
            generic_args,
            span: Span { start, end },
        })
    }

    /// 读取引用路径。关联类型定义中的末尾 `.Item =` 不属于 trait 引用。
    fn parse_reference_path(
        &mut self,
        associated_definition: bool,
    ) -> Option<(Vec<String>, Token, usize)> {
        let mut name = self.expect(TokenKind::Identifier)?;
        let start = name.span.start;
        let mut qualifier = vec![];
        while self.check(TokenKind::Dot) && self.check_n(TokenKind::Identifier, 1) {
            if associated_definition && self.check_n(TokenKind::Assign, 2) {
                break;
            }
            self.advance();
            qualifier.push(name.slice);
            name = self.expect(TokenKind::Identifier)?;
        }
        Some((qualifier, name, start))
    }

    /// 解析 `dyn Trait<Args, Item = Type>`（对应文法 `dynamicType`）。
    fn parse_dynamic_type(&mut self) -> Option<TypeExpr> {
        let start = self.advance()?.span.start;
        let (qualifier, name, trait_start) = self.parse_reference_path(false)?;
        let mut end = name.span.end;
        let mut generic_args = vec![];
        let mut bindings = vec![];
        if self.eat(TokenKind::LessThan).is_some() {
            loop {
                if self.check(TokenKind::Identifier) && self.check_n(TokenKind::Assign, 1) {
                    let name = self.expect(TokenKind::Identifier)?;
                    self.expect(TokenKind::Assign)?;
                    let ty = self.parse_type_expr()?;
                    bindings.push(AssociatedTypeBinding {
                        name: name.slice,
                        name_span: name.span,
                        ty,
                        span: Span {
                            start: name.span.start,
                            end: self.last_end(),
                        },
                    });
                } else if bindings.is_empty() {
                    generic_args.push(self.parse_type_expr()?);
                } else {
                    self.error_here("位置泛型实参应写在关联类型绑定之前");
                    return None;
                }
                if self.eat(TokenKind::Comma).is_none() {
                    break;
                }
            }
            end = self.expect_angle_close()?.span.end;
        }
        let trait_ref = TypeExpr::Reference {
            qualifier,
            name: name.slice,
            generic_args,
            span: Span {
                start: trait_start,
                end,
            },
        };
        Some(TypeExpr::Dynamic {
            trait_ref: Box::new(trait_ref),
            bindings,
            span: Span { start, end },
        })
    }

    /// trait 中声明 `type Item;`，class / struct 中定义 `type Trait<T>.Item = Type;`。
    pub(crate) fn parse_associated_type_member(
        &mut self,
        in_trait: bool,
    ) -> Option<AssociatedTypeMember> {
        let start = self.expect(TokenKind::Type)?.span.start;
        let qualifier = if in_trait {
            None
        } else {
            let qualifier = self.parse_type_reference(true)?;
            self.expect(TokenKind::Dot)?;
            Some(qualifier)
        };
        let name = self.expect(TokenKind::Identifier)?;
        let ty = if in_trait {
            None
        } else {
            self.expect(TokenKind::Assign)?;
            Some(self.parse_type_expr()?)
        };
        let end = self.expect(TokenKind::SemiColon)?.span.end;
        Some(AssociatedTypeMember {
            name: name.slice,
            name_span: name.span,
            qualifier,
            ty,
            span: Span { start, end },
        })
    }

    /// 解析类型参数列表 `<T, U: A + B>`（对应文法 `typeParameters`）。
    ///
    /// 前置：游标位于 `<`。
    pub(crate) fn parse_type_parameters(&mut self) -> Vec<TypeParameter> {
        let mut parameters = vec![];
        if self.eat(TokenKind::LessThan).is_none() {
            return parameters;
        }
        while let Some(name_token) = self.expect(TokenKind::Identifier) {
            let mut bound = None;
            let mut additional_bounds = vec![];
            let mut end = name_token.span.end;
            if self.eat(TokenKind::Colon).is_some()
                && let Some(ty) = self.parse_type_expr()
            {
                end = self.last_end();
                bound = Some(ty);
                while self.eat(TokenKind::Plus).is_some() {
                    let Some(ty) = self.parse_type_expr() else {
                        break;
                    };
                    end = self.last_end();
                    additional_bounds.push(ty);
                }
            }
            parameters.push(TypeParameter {
                name: name_token.slice,
                bound,
                additional_bounds,
                span: Span {
                    start: name_token.span.start,
                    end,
                },
            });
            if self.eat(TokenKind::Comma).is_none() {
                break;
            }
        }
        self.expect_angle_close();
        parameters
    }

    /// 解析具名参数列表 `(a: int, b: string = "x")`（对应文法 `parameterList`）。
    ///
    /// 类型可省略（`func foo(a)`）；默认值只允许出现在具名参数形态中。
    /// 返回参数列表与整对括号的区间。
    pub(crate) fn parse_typed_params(&mut self) -> Option<(Vec<Param>, Span)> {
        // with 表头内嵌套的参数列表属于「括号内部」：其中的 `as` 一律按 cast
        // 处理，不参与 with 绑定判定（E-02）
        self.with_shield += 1;
        let result = self.parse_typed_params_inner();
        self.with_shield -= 1;
        result
    }

    /// [`Parser::parse_typed_params`] 的实体（with 屏蔽由外层包装负责）。
    fn parse_typed_params_inner(&mut self) -> Option<(Vec<Param>, Span)> {
        let open = self.expect(TokenKind::OpenParen)?;
        let start = open.span.start;
        let mut params = vec![];
        if !self.check(TokenKind::CloseParen) {
            loop {
                let name_token = self.expect(TokenKind::Identifier)?;
                let mut ty = None;
                let mut default = None;
                let mut end = name_token.span.end;
                if self.eat(TokenKind::Colon).is_some() {
                    let parsed = self.parse_type_expr()?;
                    end = parsed.span().end;
                    ty = Some(parsed);
                }
                if self.eat(TokenKind::Assign).is_some() {
                    let expr = self.parse_expression()?;
                    end = expr.span().end;
                    default = Some(expr);
                }
                params.push(Param {
                    name: name_token.slice,
                    ty,
                    default,
                    span: Span {
                        start: name_token.span.start,
                        end,
                    },
                });
                if self.eat(TokenKind::Comma).is_none() {
                    break;
                }
                if self.check(TokenKind::CloseParen) {
                    break;
                }
            }
        }
        let close = self.expect(TokenKind::CloseParen)?;
        Some((
            params,
            Span {
                start,
                end: close.span.end,
            },
        ))
    }

    /// 解析可选返回类型注解：`-> T` 或 `: T`，两者等价地落到 `Option<TypeExpr>`。
    ///
    /// 返回 `(是否出现注解, 类型)`：出现注解但解析失败时第二项为 None，
    /// 由调用方决定如何报诊断。
    ///
    /// 注解的类型之后允许紧跟 `=>`（lambda 返回注解 `x: T => ...`、
    /// match 类型模式 `case : T => ...`）：这里的 `=>` 属于外层语法，
    /// 解析期间置 [`Parser::allow_arrow_after_type`] 抑制「类型位 `=>`」诊断。
    pub(crate) fn parse_return_type(&mut self) -> (bool, Option<TypeExpr>) {
        if self.eat(TokenKind::ReturnArrow).is_some() || self.eat(TokenKind::Colon).is_some() {
            let was_allowed = std::mem::replace(&mut self.allow_arrow_after_type, true);
            let ty = self.parse_type_expr();
            self.allow_arrow_after_type = was_allowed;
            return (true, ty);
        }
        (false, None)
    }
}
