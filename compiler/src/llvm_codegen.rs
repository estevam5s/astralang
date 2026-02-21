//! Módulo de Geração de Código LLVM Real
//!
//! Usa a biblioteca inkwell para gerar código de máquina real

use crate::ir::{IRBlock, IRConstant, IRFunction, IRModule, IROp, IRValue};
use crate::CompileError;
use std::path::Path;

#[cfg(feature = "llvm")]
pub mod llvm_codegen {
    use inkwell::builder::Builder;
    use inkwell::context::Context;
    use inkwell::execution_engine::ExecutionEngine;
    use inkwell::module::Module;
    use inkwell::targets::{OptimizationLevel, RelocMode, Target, TargetData, TargetMachine};
    use inkwell::values::{BasicValueEnum, FunctionValue, PointerValue};
    use std::collections::HashMap;

    pub struct LLVMCodeGen {
        context: Context,
        module: Module,
        builder: Builder,
        functions: HashMap<String, FunctionValue>,
    }

    impl LLVMCodeGen {
        pub fn new(name: &str) -> Self {
            let context = Context::create();
            let module = context.create_module(name);
            let builder = context.create_builder();

            Self {
                context,
                module,
                builder,
                functions: HashMap::new(),
            }
        }

        pub fn generate(&mut self, ir: &IRModule) -> Result<String, String> {
            // Gerar declarações de funções
            for func in &ir.functions {
                self.generate_function_decl(func)?;
            }

            // Gerar implementação de funções
            for func in &ir.functions {
                self.generate_function_impl(func)?;
            }

            Ok(self.module.print_to_string().unwrap().to_string())
        }

        fn generate_function_decl(&mut self, func: &IRFunction) -> Result<(), String> {
            let return_type = self.llvm_type(&func.return_type);
            let param_types: Vec<_> = func.params.iter().map(|(_, t)| self.llvm_type(t)).collect();

            let fn_type = return_type.fn_type(&param_types, false);
            let function = self.module.add_function(&func.name, fn_type, None);
            self.functions.insert(func.name.clone(), function);

            Ok(())
        }

        fn generate_function_impl(&mut self, func: &IRFunction) -> Result<(), String> {
            let function = self
                .functions
                .get(&func.name)
                .ok_or_else(|| format!("Function {} not found", func.name))?;

            // Criar básica entry block
            let entry = self.context.append_basic_block(function, "entry");
            self.builder.position_at_end(entry);

            // Gerar instruções do bloco
            for block in &func.blocks {
                self.generate_block(block)?;
            }

            Ok(())
        }

        fn generate_block(&mut self, block: &IRBlock) -> Result<(), String> {
            for (op, _) in &block.instructions {
                self.generate_instruction(op)?;
            }
            Ok(())
        }

        fn generate_instruction(&mut self, op: &IROp) -> Result<(), String> {
            match op {
                IROp::Ret(val) => {
                    if let Some(v) = val {
                        let llvm_val = self.generate_value(v)?;
                        self.builder.build_return(Some(&llvm_val));
                    } else {
                        self.builder.build_return(None);
                    }
                    Ok(())
                }
                IROp::Add(l, r) => {
                    let lhs = self.generate_value(l)?;
                    let rhs = self.generate_value(r)?;
                    let result = self.builder.build_add(lhs, rhs, "add_result");
                    Ok(())
                }
                IROp::Sub(l, r) => {
                    let lhs = self.generate_value(l)?;
                    let rhs = self.generate_value(r)?;
                    let result = self.builder.build_sub(lhs, rhs, "sub_result");
                    Ok(())
                }
                IROp::Mul(l, r) => {
                    let lhs = self.generate_value(l)?;
                    let rhs = self.generate_value(r)?;
                    let result = self.builder.build_mul(lhs, rhs, "mul_result");
                    Ok(())
                }
                IROp::Div(l, r) => {
                    let lhs = self.generate_value(l)?;
                    let rhs = self.generate_value(r)?;
                    let result = self.builder.build_signed_div(lhs, rhs, "div_result");
                    Ok(())
                }
                IROp::Call(name, args) => {
                    let function = self
                        .functions
                        .get(name)
                        .ok_or_else(|| format!("Function {} not found", name))?;

                    let mut llvm_args = Vec::new();
                    for arg in args {
                        llvm_args.push(self.generate_value(arg)?);
                    }

                    let call = self
                        .builder
                        .build_call(*function, &llvm_args, "call_result");
                    Ok(())
                }
                _ => Ok(()),
            }
        }

        fn generate_value(&self, val: &IRValue) -> Result<BasicValueEnum, String> {
            match val {
                IRValue::Constant(c) => self.generate_constant(c),
                IRValue::Local(name) => {
                    // Por implementar - procurar por variável local
                    Err(format!("Local variable {} not implemented", name))
                }
                IRValue::Global(name) => {
                    // Por implementar - procurar por global
                    Err(format!("Global {} not implemented", name))
                }
                IRValue::Register(n) => Err(format!("Register {} not implemented", n)),
                IRValue::Null => Ok(self.context.const_null(self.context.i64_type()).into()),
            }
        }

        fn generate_constant(&self, c: &IRConstant) -> Result<BasicValueEnum, String> {
            match c {
                IRConstant::Int(n) => {
                    Ok(self.context.i64_type().const_int(*n as u64, false).into())
                }
                IRConstant::Float(f) => Ok(self.context.f64_type().const_float(*f).into()),
                IRConstant::Bool(b) => Ok(self
                    .context
                    .bool_type()
                    .const_int(if *b { 1 } else { 0 }, false)
                    .into()),
                IRConstant::String(s) => {
                    // Criar string global
                    let string_const = self.context.const_string(s.as_bytes(), false);
                    let global = self
                        .module
                        .add_global(string_const.get_type(), None, ".str");
                    global.set_initializer(&string_const);
                    Ok(global.as_pointer_value().into())
                }
                IRConstant::Null => Ok(self.context.i8_type().const_null().into()),
            }
        }

        fn llvm_type(&self, ty: &crate::ast::Type) -> inkwell::types::BasicTypeEnum {
            use crate::ast::Type;
            match ty {
                Type::Void => self.context.void_type().into(),
                Type::Bool => self.context.bool_type().into(),
                Type::Int8 => self.context.i8_type().into(),
                Type::Int16 => self.context.i16_type().into(),
                Type::Int32 => self.context.i32_type().into(),
                Type::Int64 => self.context.i64_type().into(),
                Type::Int128 => self.context.i128_type().into(),
                Type::UInt8 => self.context.i8_type().into(),
                Type::UInt16 => self.context.i16_type().into(),
                Type::UInt32 => self.context.i32_type().into(),
                Type::UInt64 => self.context.i64_type().into(),
                Type::UInt128 => self.context.i128_type().into(),
                Type::Float32 => self.context.f32_type().into(),
                Type::Float64 => self.context.f64_type().into(),
                Type::Char => self.context.i8_type().into(),
                Type::Str | Type::String => self
                    .context
                    .i8_type()
                    .ptr_type(inkwell::AddressSpace::default())
                    .into(),
                _ => self.context.i64_type().into(),
            }
        }

        pub fn compile_to_file(&self, path: &Path) -> Result<(), String> {
            // Configurar target
            Target::initialize_native(&Default::default()).map_err(|e| e.to_string())?;

            let target = Target::from_name("x86_64").ok_or("x86_64 target not available")?;
            let target_machine = target
                .create_target_machine(
                    &TargetMachine::create_triple("x86_64-apple-darwin"),
                    "haswell",
                    "",
                    OptimizationLevel::Aggressive,
                    RelocMode::Default,
                )
                .ok_or("Failed to create target machine")?;

            // Emitir código de máquina
            target_machine
                .write_to_file(&self.module, inkwell::targets::FileType::Object, path)
                .map_err(|e| e.to_string())?;

            Ok(())
        }
    }
}

/// Gera código executável usando LLVM
/// Retorna o caminho do arquivo de saída
pub fn generate_executable(ir: &IRModule, output: &Path) -> Result<String, CompileError> {
    #[cfg(feature = "llvm")]
    {
        let path_str = output.to_string_lossy().to_string();
        let object_path = format!(
            "{}.o",
            path_str.trim_end_matches(".exe").trim_end_matches(".out")
        );

        let mut codegen = llvm_codegen::LLVMCodeGen::new("astrac");

        // Gerar IR LLVM
        codegen.generate(ir).map_err(|e| CompileError {
            message: format!("LLVM generation failed: {}", e),
            line: 0,
            column: 0,
            filename: String::new(),
        })?;

        // Compilar para arquivo objeto
        codegen
            .compile_to_file(Path::new(&object_path))
            .map_err(|e| CompileError {
                message: format!("LLVM compilation failed: {}", e),
                line: 0,
                column: 0,
                filename: String::new(),
            })?;

        Ok(object_path)
    }

    #[cfg(not(feature = "llvm"))]
    {
        Err(CompileError {
            message: "LLVM not enabled. Compile with --features llvm".to_string(),
            line: 0,
            column: 0,
            filename: String::new(),
        })
    }
}
