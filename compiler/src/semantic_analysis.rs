//! Módulo de Análise Semântica Completa
//!
//! Resolução de nomes, validação de escopo e verificação semântica

use crate::ast::*;
use crate::CompileError;
use std::collections::HashMap;

#[derive(Clone)]
pub struct Scope {
    pub parent: Option<usize>,
    pub symbols: HashMap<String, Symbol>,
}

impl Scope {
    pub fn new(parent: Option<usize>) -> Self {
        Self {
            parent,
            symbols: HashMap::new(),
        }
    }

    pub fn define(&mut self, name: String, symbol: Symbol) {
        self.symbols.insert(name, symbol);
    }

    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        self.symbols.get(name)
    }
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub symbol_type: Option<Type>,
    pub visibility: Visibility,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq)]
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
    EnumVariant,
    SelfParameter,
}

pub struct SemanticAnalyzer {
    scopes: Vec<Scope>,
    current_scope: usize,
    errors: Vec<CompileError>,
    struct_fields: HashMap<String, Vec<(String, Type, Visibility)>>,
    enum_variants: HashMap<String, Vec<(String, Vec<Type>)>>,
    function_signatures: HashMap<String, (Vec<(String, Type)>, Option<Type>)>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        let global_scope = Scope::new(None);

        Self {
            scopes: vec![global_scope],
            current_scope: 0,
            errors: Vec::new(),
            struct_fields: HashMap::new(),
            enum_variants: HashMap::new(),
            function_signatures: HashMap::new(),
        }
    }

    pub fn analyze(&mut self, ast: &ASTNode) -> Result<ASTNode, CompileError> {
        self.collect_declarations(ast)?;
        self.validate_node(ast)?;

        if !self.errors.is_empty() {
            return Err(self.errors[0].clone());
        }

        Ok(ast.clone())
    }

    fn collect_declarations(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        match node {
            ASTNode::Program(decls) => {
                for decl in decls {
                    self.collect_declarations(decl)?;
                }
            }
            ASTNode::Module(module) => {
                self.define_symbol(
                    module.name.clone(),
                    SymbolKind::Module,
                    None,
                    Visibility::Public,
                    0,
                    0,
                );

                self.enter_scope();

                for item in &module.items {
                    self.collect_declarations(item)?;
                }

                self.exit_scope();
            }
            ASTNode::Struct(decl) => {
                let fields: Vec<(String, Type, Visibility)> = decl
                    .fields
                    .iter()
                    .map(|f| (f.name.clone(), f.field_type.clone(), f.vis.clone()))
                    .collect();
                self.struct_fields.insert(decl.name.clone(), fields);

                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Struct,
                    Some(Type::Named(decl.name.clone())),
                    decl.vis.clone(),
                    0,
                    0,
                );
            }
            ASTNode::Entity(decl) => {
                let fields: Vec<(String, Type, Visibility)> = decl
                    .fields
                    .iter()
                    .map(|f| (f.name.clone(), f.field_type.clone(), f.vis.clone()))
                    .collect();
                self.struct_fields.insert(decl.name.clone(), fields);

                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Entity,
                    Some(Type::Named(decl.name.clone())),
                    decl.vis.clone(),
                    0,
                    0,
                );
            }
            ASTNode::Enum(decl) => {
                let variants: Vec<(String, Vec<Type>)> = decl
                    .variants
                    .iter()
                    .map(|v| (v.name.clone(), v.data.clone()))
                    .collect();
                self.enum_variants.insert(decl.name.clone(), variants);

                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Enum,
                    Some(Type::Enum(decl.name.clone())),
                    decl.vis.clone(),
                    0,
                    0,
                );
            }
            ASTNode::Contract(decl) => {
                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Contract,
                    Some(Type::Contract(decl.name.clone())),
                    Visibility::Public,
                    0,
                    0,
                );
            }
            ASTNode::Function(decl) => {
                let params: Vec<(String, Type)> = decl
                    .params
                    .iter()
                    .map(|p| (p.name.clone(), p.param_type.clone()))
                    .collect();
                self.function_signatures
                    .insert(decl.name.clone(), (params, decl.return_type.clone()));

                self.define_symbol(
                    decl.name.clone(),
                    SymbolKind::Function,
                    decl.return_type.clone(),
                    decl.vis.clone(),
                    0,
                    0,
                );
            }
            _ => {}
        }
        Ok(())
    }

    fn validate_node(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        match node {
            ASTNode::Program(decls) => {
                for decl in decls {
                    self.validate_node(decl)?;
                }
            }
            ASTNode::Function(func) => {
                self.enter_scope();

                for param in &func.params {
                    let kind = if param.name == "self" {
                        SymbolKind::SelfParameter
                    } else {
                        SymbolKind::Param
                    };
                    self.define_symbol(
                        param.name.clone(),
                        kind,
                        Some(param.param_type.clone()),
                        Visibility::Private,
                        0,
                        0,
                    );
                }

                if let Some(body) = &func.body {
                    self.validate_node(&ASTNode::Block(body.clone()))?;
                }

                self.exit_scope();
            }
            ASTNode::Block(block) => {
                for stmt in &block.stmts {
                    self.validate_node(stmt)?;
                }
            }
            ASTNode::Let {
                name,
                value: _,
                var_type,
                is_mut: _,
            } => {
                self.define_symbol(
                    name.clone(),
                    SymbolKind::Variable,
                    var_type.clone(),
                    Visibility::Private,
                    0,
                    0,
                );
            }
            ASTNode::If(if_stmt) => {
                self.validate_node(&ASTNode::Block(if_stmt.then_block.clone()))?;
                if let Some(else_block) = &if_stmt.else_block {
                    self.validate_node(else_block)?;
                }
            }
            ASTNode::While(while_stmt) => {
                self.validate_node(&ASTNode::Block(while_stmt.body.clone()))?;
            }
            ASTNode::For(for_stmt) => {
                self.validate_node(&ASTNode::Block(for_stmt.body.clone()))?;
            }
            ASTNode::Match(match_stmt) => {
                for arm in &match_stmt.arms {
                    self.validate_node(&arm.body)?;
                }
            }
            ASTNode::Module(module) => {
                self.enter_scope();
                for item in &module.items {
                    self.validate_node(item)?;
                }
                self.exit_scope();
            }
            ASTNode::Expr(_) => {}
            _ => {}
        }
        Ok(())
    }

    fn enter_scope(&mut self) {
        let new_scope = Scope::new(Some(self.current_scope));
        self.scopes.push(new_scope);
        self.current_scope = self.scopes.len() - 1;
    }

    fn exit_scope(&mut self) {
        if let Some(parent) = self.scopes[self.current_scope].parent {
            self.current_scope = parent;
        }
    }

    fn define_symbol(
        &mut self,
        name: String,
        kind: SymbolKind,
        symbol_type: Option<Type>,
        visibility: Visibility,
        line: usize,
        column: usize,
    ) {
        let symbol = Symbol {
            name: name.clone(),
            kind,
            symbol_type,
            visibility,
            line,
            column,
        };

        if self.current_scope < self.scopes.len() {
            self.scopes[self.current_scope].define(name, symbol);
        }
    }

    fn lookup_symbol(&self, name: &str) -> bool {
        let mut scope_idx = self.current_scope;

        while scope_idx < self.scopes.len() {
            if self.scopes[scope_idx].symbols.contains_key(name) {
                return true;
            }

            if let Some(parent) = self.scopes[scope_idx].parent {
                scope_idx = parent;
            } else {
                break;
            }
        }

        false
    }

    fn add_error(&mut self, message: String, line: usize, column: usize) {
        self.errors.push(CompileError {
            message,
            line,
            column,
            filename: String::new(),
        });
    }
}

pub fn analyze(ast: &ASTNode) -> Result<ASTNode, CompileError> {
    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze(ast)
}
