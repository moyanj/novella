//! 通过真实原生程序验证纯 Novella 数学实现，输入输出均保留 IEEE 位模式。

#![cfg(all(target_os = "linux", target_arch = "x86_64"))]

use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

const MATH_PROGRAM: &str = r#"
@no_alloc;
from "std:core/math" import fabs, trunc, ceil, floor, round, sqrt;

// 测试传输只依赖宿主字节流，不使用 libc/libm 的数学运算或浮点格式化。
extern func read(fd: i32, buffer: u8*, size: usize) -> isize;
extern func write(fd: i32, buffer: u8*, size: usize) -> isize;

func fromBits(bits: u64) -> f64 {
    let address = &bits;
    unsafe { return *(address as f64*); }
}

func emit(value: f64) -> boolean {
    let address = &value;
    unsafe { return write(1, address as u8*, 8) == 8; }
}

func main() -> int {
    let bits: u64 = 0;
    let address = &bits;
    while (true) {
        let count: isize = 0;
        unsafe { count = read(0, address as u8*, 8); }
        if (count == 0) { return 0; }
        if (count != 8) { return 1; }
        let value = fromBits(bits);
        if (emit(fabs(value)) == false) { return 2; }
        if (emit(trunc(value)) == false) { return 2; }
        if (emit(ceil(value)) == false) { return 2; }
        if (emit(floor(value)) == false) { return 2; }
        if (emit(round(value)) == false) { return 2; }
        if (emit(sqrt(value)) == false) { return 2; }
    }
    return 3;
}
"#;

fn evaluate(inputs: &[f64]) -> Vec<[f64; 6]> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let temporary = tempfile::tempdir().expect("创建数学回归临时目录");
    let source = temporary.path().join("math.nov");
    let executable = temporary.path().join("math");
    std::fs::write(&source, MATH_PROGRAM).expect("写入数学原生测试");
    let compilation = Command::new(env!("CARGO_BIN_EXE_novella"))
        .current_dir(&workspace)
        .arg("compile")
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .expect("启动数学测试编译器");
    assert!(
        compilation.status.success(),
        "数学程序编译失败：\n{}\n{}",
        String::from_utf8_lossy(&compilation.stdout),
        String::from_utf8_lossy(&compilation.stderr)
    );

    let mut child = Command::new(&executable)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("启动数学原生程序");
    let mut stdin = child.stdin.take().expect("取得数学程序输入");
    let bytes: Vec<u8> = inputs
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect();
    // 同时排空输出，避免大量边界样本填满管道后互相等待。
    let writer = std::thread::spawn(move || stdin.write_all(&bytes));
    let result = child.wait_with_output().expect("等待数学原生程序");
    writer
        .join()
        .expect("等待数学输入线程")
        .expect("写入 IEEE 位模式");
    assert!(
        result.status.success(),
        "数学原生程序退出异常：{:?}\n{}",
        result.status.code(),
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout.len(), inputs.len() * 6 * 8, "结果数量");
    result
        .stdout
        .as_chunks::<{ 6 * 8 }>()
        .0
        .iter()
        .map(|row| {
            std::array::from_fn(|column| {
                let start = column * 8;
                f64::from_ne_bytes(row[start..start + 8].try_into().expect("完整浮点结果"))
            })
        })
        .collect()
}

fn boundary_inputs() -> Vec<f64> {
    let mut bits = vec![
        0,
        1,
        2,
        3,
        0x0007_FFFF_FFFF_FFFF,
        0x000F_FFFF_FFFF_FFFE,
        0x000F_FFFF_FFFF_FFFF,
        f64::INFINITY.to_bits(),
        0x7FF8_0000_0000_0000,
        0x7FF8_1234_5678_9ABC,
        0x7FF0_0000_0000_0001,
    ];
    for center in [
        0.5_f64,
        1.0,
        1.5,
        2.0,
        2.5,
        10.0,
        2.0_f64.powi(51),
        2.0_f64.powi(52),
        2.0_f64.powi(53),
        2.0_f64.powi(63),
        f64::MIN_POSITIVE,
        f64::MAX,
    ] {
        for offset in -2_i64..=2 {
            bits.push(
                center
                    .to_bits()
                    .checked_add_signed(offset)
                    .expect("边界位模式"),
            );
        }
    }
    // 覆盖次正规数每个二进制数量级的相邻位模式。
    for bit in 0..52 {
        let center = 1_u64 << bit;
        bits.extend([center - 1, center, center + 1]);
    }

    // 每个正规指数都覆盖不同尾数，另取确定性伪随机值与平方附近值。
    for exponent in 1_u64..=2046 {
        for fraction in [0, 1, 0x0007_FFFF_FFFF_FFFF, 0x000F_FFFF_FFFF_FFFF] {
            bits.push((exponent << 52) | fraction);
        }
    }
    let mut state = 0x736F_6D65_7073_6575_u64;
    for _ in 0..4096 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        bits.push(state);
    }
    for root in [0.1_f64, 0.5, 1.0, 1.5, 2.0, 3.0, 10.0, 1.0e-150, 1.0e150] {
        let square = (root * root).to_bits();
        bits.extend([square - 1, square, square + 1]);
    }
    // 对每个样本同时检查正负号，覆盖负零、负次正规数与负大值。
    let magnitudes: Vec<u64> = bits
        .iter()
        .map(|value| value & 0x7FFF_FFFF_FFFF_FFFF)
        .collect();
    bits = magnitudes.clone();
    bits.extend(magnitudes.into_iter().map(|value| value | (1_u64 << 63)));
    bits.sort_unstable();
    bits.dedup();
    bits.into_iter().map(f64::from_bits).collect()
}

#[test]
fn math_ieee_edges_rounding_and_sqrt_accuracy() {
    let inputs = boundary_inputs();
    let outputs = evaluate(&inputs);
    let mut maximum_sqrt_ulps = 0;
    let mut finite_sqrt_cases = 0;
    for (&input, actual) in inputs.iter().zip(outputs) {
        let expected = [
            input.abs(),
            input.trunc(),
            input.ceil(),
            input.floor(),
            input.round(),
            input.sqrt(),
        ];
        for (index, name) in ["fabs", "trunc", "ceil", "floor", "round", "sqrt"]
            .into_iter()
            .enumerate()
        {
            let got = actual[index];
            let want = expected[index];
            if name == "fabs" {
                assert_eq!(
                    got.to_bits(),
                    input.to_bits() & 0x7FFF_FFFF_FFFF_FFFF,
                    "fabs 必须只清除符号位：输入 {:#018x}",
                    input.to_bits()
                );
            } else if want.is_nan() {
                assert!(got.is_nan(), "{name}({input:?}) 应返回 NaN，得到 {got:?}");
            } else if name == "sqrt" && input.is_finite() && input > 0.0 {
                assert!(
                    got.is_finite() && got > 0.0,
                    "sqrt({input:?}) 的量级错误：{got:?}"
                );
                let ulps = got.to_bits().abs_diff(want.to_bits());
                maximum_sqrt_ulps = maximum_sqrt_ulps.max(ulps);
                finite_sqrt_cases += 1;
                // Rust sqrt 为正确舍入参考；Newton 末步的除法、加法各会舍入，留 2 ULP 余量。
                assert!(
                    ulps <= 2,
                    "sqrt({input:?})：得到 {got:?}，参考 {want:?}，相差 {ulps} ULP"
                );
            } else {
                assert_eq!(
                    got.to_bits(),
                    want.to_bits(),
                    "{name}({input:?}) 位模式不一致：得到 {got:?}，参考 {want:?}"
                );
            }
        }
    }
    eprintln!(
        "数学边界回归：{} 个输入，{finite_sqrt_cases} 个有限正数平方根，最大误差 {maximum_sqrt_ulps} ULP",
        inputs.len()
    );
}
