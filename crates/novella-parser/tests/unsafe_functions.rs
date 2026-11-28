//! 不安全函数声明、方法组合修饰符及函数类型的语法回归。

use novella_ast::{
    program::{ClassMember, Item},
    types::TypeExpr,
};
use novella_core::token::TokenKind;
use novella_lexer::lexer;
use novella_parser::{Parser, ParserInput};

#[test]
fn unsafe_declarations_and_function_types_preserve_ast_flags() {
    let source = r#"
pub unsafe func read(p: int*) -> int { unsafe { return *p; } }
unsafe async func later() {}
async unsafe func laterAgain() {}
struct Buffer {
    pri static unsafe func first(p: int*) -> int { unsafe { return *p; } }
    pub unsafe static func second() {}
    pub unsafe func get(self) -> int { return 1; }
}
type Reader = unsafe func (int*) -> int;
type Nested = func (unsafe func () -> int) -> unsafe func () -> int;
func safe() {}
"#;
    let mut lexed = lexer(source);
    assert!(lexed.errors.is_empty(), "{:?}", lexed.errors);
    lexed
        .tokens
        .retain(|token| token.kind != TokenKind::LineComment);
    let parsed = Parser::new(ParserInput {
        tokens: lexed.tokens,
        file: "unsafe.nov".into(),
    })
    .parse();
    assert!(parsed.diagnostics.is_empty(), "{:?}", parsed.diagnostics);
    for index in 0..3 {
        let Item::Function(function) = &parsed.program.items[index] else {
            panic!("应为函数");
        };
        assert!(function.is_unsafe);
        assert!(function.r#type.as_ref().unwrap().is_unsafe);
        assert_eq!(function.is_async, index != 0);
    }
    let Item::Struct(buffer) = &parsed.program.items[3] else {
        panic!("应为结构体");
    };
    for (index, member) in buffer.members.iter().enumerate() {
        let ClassMember::Method(method) = member else {
            panic!("应为方法");
        };
        assert!(method.is_unsafe);
        assert_eq!(method.modifiers.is_static, index != 2);
    }
    let Item::TypeAlias(alias) = &parsed.program.items[4] else {
        panic!("应为别名");
    };
    let TypeExpr::Function(reader) = &alias.alias else {
        panic!("应为函数类型");
    };
    assert!(reader.is_unsafe);
    assert_eq!(
        &source[reader.span.start..reader.span.start + "unsafe".len()],
        "unsafe"
    );
    let Item::Function(safe) = parsed.program.items.last().unwrap() else {
        panic!("应为安全函数");
    };
    assert!(!safe.is_unsafe);
    assert!(!safe.r#type.as_ref().unwrap().is_unsafe);
}
