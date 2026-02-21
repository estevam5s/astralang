//! Módulo de Análise Semântica (Stub)
//!
//! Resolução de nomes e validação básica

use crate::ast::*;
use crate::CompileError;
use std::collections::HashMap;

#[derive(Clone)]
pub struct Scope {
    _parent: Option<usize>,
    _symbols: std::collections::HashMap<String, Symbol>,
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub symbol_type: Type,
    pub visibility: Visibility,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub enum SymbolKind {
    Variable,
    Function,
    Entity,
    Struct,
    Enum,
    Contract,
    Trait,
    Field,
    Param,
    Constant,
    Module,
}

pub struct SemanticAnalyzer {
    _scopes: Vec<Scope>,
    _current_scope: usize,
    errors: Vec<CompileError>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        let global_scope = Scope {
            _parent: None,
            _symbols: std::collections::HashMap::new(),
        };

        Self {
            _scopes: vec![global_scope],
            _current_scope: 0,
            errors: Vec::new(),
        }
    }

    pub fn analyze(&mut self, ast: &ASTNode) -> Result<ASTNode, CompileError> {
        self.validate_node(ast)?;

        if !self.errors.is_empty() {
            return Err(self.errors[0].clone());
        }

        Ok(ast.clone())
    }

    fn validate_node(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        match node {
            ASTNode::Function(func) => {
                let mut params = std::collections::HashSet::new();
                for param in &func.params {
                    if params.contains(&param.name) {
                        self.errors.push(CompileError {
                            message: format!("Parâmetro duplicado: {}", param.name),
                            line: 0,
                            column: 0,
                            filename: String::new(),
                        });
                    }
                    params.insert(param.name.clone());
                }
            }
            _ => {}
        }

        Ok(())
    }
}

pub fn analyze(ast: &ASTNode) -> Result<ASTNode, CompileError> {
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze(ast)
}
