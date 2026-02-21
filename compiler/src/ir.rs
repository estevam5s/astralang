//! Módulo de Geração de IR (Intermediate Representation)
//!
//! Gera IR para otimização e geração de código

use crate::ast::*;

#[derive(Debug, Clone)]
pub enum IRValue {
    Constant(IRConstant),
    Local(String),
    Global(String),
    Register(usize),
}

#[derive(Debug, Clone)]
pub enum IRConstant {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Null,
}

#[derive(Debug, Clone)]
pub enum IROp {
    Add(IRValue, IRValue),
    Sub(IRValue, IRValue),
    Mul(IRValue, IRValue),
    Div(IRValue, IRValue),
    Load(IRValue),
    Store(IRValue, IRValue),
    Br(String),
    Ret(Option<IRValue>),
    Call(String, Vec<IRValue>),
}

#[derive(Debug, Clone)]
pub struct IRModule {
    pub functions: Vec<IRFunction>,
    pub globals: std::collections::HashMap<String, IRConstant>,
    pub strings: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
pub struct IRFunction {
    pub name: String,
    pub return_type: Type,
    pub params: Vec<(String, Type)>,
    pub blocks: Vec<IRBlock>,
}

#[derive(Debug, Clone)]
pub struct IRBlock {
    pub label: String,
    pub instructions: Vec<(IROp, String)>,
}

pub struct IRGenerator {
    module: IRModule,
    _register_counter: usize,
}

impl IRGenerator {
    pub fn new() -> Self {
        Self {
            module: IRModule {
                functions: Vec::new(),
                globals: std::collections::HashMap::new(),
                strings: Vec::new(),
            },
            _register_counter: 0,
        }
    }

    pub fn generate(mut self, ast: &ASTNode) -> IRModule {
        self.visit_node(ast);
        self.module
    }

    #[allow(dead_code)]
    fn new_register(&mut self) -> IRValue {
        self._register_counter += 1;
        IRValue::Register(self._register_counter - 1)
    }

    fn visit_node(&mut self, node: &ASTNode) -> IRValue {
        match node {
            ASTNode::Program(decls) => {
                for decl in decls {
                    self.visit_node(decl);
                }
                IRValue::Constant(IRConstant::Int(0))
            }

            ASTNode::Function(func) => {
                let mut ir_func = IRFunction {
                    name: func.name.clone(),
                    return_type: func.return_type.clone().unwrap_or(Type::Void),
                    params: func
                        .params
                        .iter()
                        .map(|p| (p.name.clone(), p.param_type.clone()))
                        .collect(),
                    blocks: Vec::new(),
                };

                if let Some(_body) = &func.body {
                    let mut block = IRBlock {
                        label: "entry".to_string(),
                        instructions: Vec::new(),
                    };

                    // Generate return instruction
                    block
                        .instructions
                        .push((IROp::Ret(None), "entry".to_string()));

                    ir_func.blocks.push(block);
                }

                self.module.functions.push(ir_func);
                IRValue::Constant(IRConstant::Int(0))
            }

            _ => IRValue::Constant(IRConstant::Int(0)),
        }
    }
}

pub fn generate_ir(ast: &ASTNode) -> IRModule {
    let generator = IRGenerator::new();
    generator.generate(ast)
}
