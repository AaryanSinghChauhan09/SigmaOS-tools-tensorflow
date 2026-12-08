#![forbid(unsafe_code)]
//! SigmaOS-tools-tensorflow — tensor shape and model-signature CLI.
//!
//! Commands:
//!   shape <dims>            dims like "None,224,224,3" or "[2,3]"
//!   sig <name> --in N:S:D [--in ...] [--out N:S:D ...]
//!                           build and describe a ModelSignature
//!   dtype <name>            validate a dtype name

use std::process::ExitCode;
use tools_tensorflow::{DType, ModelSignature, TensorShape};

fn parse_dims(s: &str) -> Result<Vec<Option<i64>>, String> {
    let s = s.trim().trim_start_matches('[').trim_end_matches(']');
    if s.is_empty() {
        return Ok(Vec::new());
    }
    s.split(',')
        .map(|p| {
            let p = p.trim();
            if p.eq_ignore_ascii_case("none") || p == "?" || p == "-1" {
                Ok(None)
            } else {
                p.parse::<i64>()
                    .map(Some)
                    .map_err(|_| format!("bad dim: {p}"))
            }
        })
        .collect()
}

fn parse_dtype(s: &str) -> Result<DType, String> {
    match s.to_ascii_lowercase().as_str() {
        "float32" | "f32" => Ok(DType::Float32),
        "float64" | "f64" => Ok(DType::Float64),
        "int32" | "i32" => Ok(DType::Int32),
        "int64" | "i64" => Ok(DType::Int64),
        "bool" | "boolean" => Ok(DType::Bool),
        "string" | "str" => Ok(DType::String),
        _ => Err(format!("unknown dtype: {s}")),
    }
}

fn parse_io(spec: &str) -> Result<(String, TensorShape, DType), String> {
    let mut parts = spec.splitn(3, ':');
    let name = parts.next().unwrap_or("").to_string();
    let dims = parts.next().ok_or("missing shape")?;
    let dtype = parts.next().ok_or("missing dtype")?;
    if name.is_empty() {
        return Err("empty tensor name".to_string());
    }
    Ok((
        name,
        TensorShape::new(&parse_dims(dims)?),
        parse_dtype(dtype)?,
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: tensorflow shape <dims> | sig <name> --in N:S:D [--out N:S:D ...]");
        return ExitCode::from(2);
    }
    match args[0].as_str() {
        "shape" => {
            let Some(dims) = args.get(1) else {
                eprintln!("usage: tensorflow shape <dims>");
                return ExitCode::from(2);
            };
            match parse_dims(dims) {
                Ok(d) => {
                    let s = TensorShape::new(&d);
                    println!(
                        "rank={} elements={:?} fully_defined={}",
                        s.rank(),
                        s.num_elements(),
                        s.is_fully_defined()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "sig" => {
            let Some(name) = args.get(1) else {
                eprintln!("usage: tensorflow sig <name> [--in N:S:D] [--out N:S:D]");
                return ExitCode::from(2);
            };
            let mut sig = ModelSignature::new(name);
            let mut i = 2;
            while i < args.len() {
                let is_in = args[i] == "--in";
                let is_out = args[i] == "--out";
                if !is_in && !is_out {
                    eprintln!("unexpected arg: {}", args[i]);
                    return ExitCode::from(2);
                }
                let Some(spec) = args.get(i + 1) else {
                    eprintln!("missing spec after {}", args[i]);
                    return ExitCode::from(2);
                };
                match parse_io(spec) {
                    Ok((n, shape, dt)) => {
                        if is_in {
                            sig.add_input(&n, shape, dt);
                        } else {
                            sig.add_output(&n, shape, dt);
                        }
                    }
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                }
                i += 2;
            }
            println!(
                "model={} inputs={} outputs={}",
                sig.name,
                sig.input_count(),
                sig.output_count()
            );
            for (n, s, d) in &sig.inputs {
                println!(
                    "  in  {n}: {:?} {:?} elements={:?}",
                    s.dims,
                    d,
                    s.num_elements()
                );
            }
            for (n, s, d) in &sig.outputs {
                println!(
                    "  out {n}: {:?} {:?} elements={:?}",
                    s.dims,
                    d,
                    s.num_elements()
                );
            }
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {}", args[0]);
            ExitCode::from(2)
        }
    }
}
