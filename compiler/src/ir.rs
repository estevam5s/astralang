//! Módulo de Geração de IR (Intermediate Representation)
//!
//! Gera IR para otimização e geração de código

use crate::ast::*;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub enum IRValue {
    Constant(IRConstant),
    Local(String),
    Global(String),
    Register(usize),
    Null,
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
    Mod(IRValue, IRValue),
    // Float operations
    FAdd(IRValue, IRValue),
    FSub(IRValue, IRValue),
    FMul(IRValue, IRValue),
    FDiv(IRValue, IRValue),
    // Bit operations
    And(IRValue, IRValue),
    Or(IRValue, IRValue),
    Xor(IRValue, IRValue),
    Shl(IRValue, IRValue),
    Shr(IRValue, IRValue),
    // Comparison
    Equal(IRValue, IRValue),
    NotEqual(IRValue, IRValue),
    Less(IRValue, IRValue),
    LessEqual(IRValue, IRValue),
    Greater(IRValue, IRValue),
    GreaterEqual(IRValue, IRValue),
    // Memory operations
    Load(IRValue),
    Store(IRValue, IRValue),
    Alloca(Type),
    Global(String, IRConstant), // Global variable
    // Control flow
    Br(String),
    CondBr(IRValue, String, String),
    Ret(Option<IRValue>),
    // Function calls
    Call(String, Vec<IRValue>),
    // Advanced
    Phi(Vec<(IRValue, String)>),
    Select(IRValue, IRValue, IRValue),
    BitCast(IRValue, Type),
    Sext(IRValue, Type),
    Zext(IRValue, Type),
    Trunc(IRValue, Type),
    SIToFP(IRValue, Type),
    UIToFP(IRValue, Type),
    FPToSI(IRValue, Type),
}

#[derive(Debug, Clone)]
pub struct IRModule {
    pub functions: Vec<IRFunction>,
    pub globals: HashMap<String, IRConstant>,
    pub strings: Vec<(String, String)>,
    pub structs: HashMap<String, Vec<Type>>,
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
    #[allow(dead_code)]
    module: IRModule,
    #[allow(dead_code)]
    register_counter: usize,
    string_counter: usize,
    block_counter: usize,
    global_load_counter: usize,
    var_counter: usize,
    current_function: Option<String>,
    allocated_vars: HashMap<String, Type>,
    var_name_map: HashMap<String, String>,
    temp_types: HashMap<String, Type>,
    current_blocks: Vec<IRBlock>,
    fn_params: HashSet<String>,
}

impl IRGenerator {
    pub fn new() -> Self {
        Self {
            module: IRModule {
                functions: Vec::new(),
                globals: HashMap::new(),
                strings: Vec::new(),
                structs: HashMap::new(),
            },
            register_counter: 0,
            string_counter: 0,
            block_counter: 0,
            global_load_counter: 0,
            var_counter: 0,
            current_function: None,
            allocated_vars: HashMap::new(),
            var_name_map: HashMap::new(),
            temp_types: HashMap::new(),
            current_blocks: Vec::new(),
            fn_params: HashSet::new(),
        }
    }

    fn new_block_label(&mut self) -> String {
        self.block_counter += 1;
        format!("bb.{}", self.block_counter - 1)
    }

    fn add_block(&mut self, mut block: IRBlock) -> String {
        let label = block.label.clone();
        self.current_blocks.push(block);
        label
    }

    pub fn generate(mut self, ast: &ASTNode) -> IRModule {
        self.visit_node(ast);
        self.module
    }

    #[allow(dead_code)]
    fn new_register(&mut self) -> IRValue {
        self.register_counter += 1;
        IRValue::Register(self.register_counter - 1)
    }

    fn new_string(&mut self, value: &str) -> String {
        self.string_counter += 1;
        let name = format!("str.{}", self.string_counter - 1);
        self.module.strings.push((name.clone(), value.to_string()));
        name
    }

    #[allow(dead_code)]
    fn new_block(&mut self) -> String {
        self.block_counter += 1;
        format!("bb.{}", self.block_counter - 1)
    }

    fn visit_node(&mut self, node: &ASTNode) -> IRValue {
        match node {
            ASTNode::Program(decls) => {
                let mut main_stmts: Vec<ASTNode> = Vec::new();
                let mut has_main = false;

                for decl in decls {
                    match decl {
                        ASTNode::Function(f) if f.name == "main" => {
                            has_main = true;
                            self.visit_node(decl);
                        }
                        ASTNode::Function(_) => {
                            self.visit_node(decl);
                        }
                        ASTNode::Static(_) | ASTNode::Const(_) => {
                            // Process static/const variables at program level
                            self.visit_node(decl);
                        }
                        other => {
                            main_stmts.push(other.clone());
                        }
                    }
                }

                if !main_stmts.is_empty() && !has_main {
                    self.current_blocks = Vec::new();
                    let mut main_func = IRFunction {
                        name: "_astrac_start".to_string(),
                        return_type: Type::Void,
                        params: Vec::new(),
                        blocks: Vec::new(),
                    };

                    let mut block = IRBlock {
                        label: "entry".to_string(),
                        instructions: Vec::new(),
                    };

                    for stmt in main_stmts {
                        self.visit_statement(&mut block, &stmt);
                    }

                    if !block
                        .instructions
                        .iter()
                        .any(|(op, _)| matches!(op, IROp::Ret(_)))
                    {
                        block
                            .instructions
                            .push((IROp::Ret(None), "ret".to_string()));
                    }
                    main_func.blocks.push(block);

                    for extra_block in &self.current_blocks {
                        main_func.blocks.push(extra_block.clone());
                    }

                    self.module.functions.push(main_func);
                    self.current_blocks = Vec::new();
                }

                IRValue::Constant(IRConstant::Int(0))
            }

            ASTNode::Function(func) => {
                self.current_function = Some(func.name.clone());
                self.block_counter = 0;
                self.current_blocks = Vec::new();
                self.allocated_vars.clear();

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

                for param in &func.params {
                    self.allocated_vars
                        .insert(param.name.clone(), param.param_type.clone());
                    self.fn_params.insert(param.name.clone());
                }

                if let Some(body) = &func.body {
                    let mut block = IRBlock {
                        label: "entry".to_string(),
                        instructions: Vec::new(),
                    };

                    let mut last_expr_value: Option<IRValue> = None;

                    for (idx, stmt) in body.stmts.iter().enumerate() {
                        let is_last = idx == body.stmts.len() - 1;

                        if is_last {
                            if let ASTNode::Expr(e) = stmt {
                                let val = self.visit_expr_block(e, &mut block);
                                if func.return_type != Some(Type::Void)
                                    && func.return_type.is_some()
                                {
                                    block
                                        .instructions
                                        .push((IROp::Ret(Some(val.clone())), "ret".to_string()));
                                } else {
                                    block
                                        .instructions
                                        .push((IROp::Ret(None), "ret".to_string()));
                                }
                                last_expr_value = Some(val);
                            } else {
                                self.visit_statement(&mut block, stmt);
                            }
                        } else {
                            self.visit_statement(&mut block, stmt);
                        }
                    }

                    if last_expr_value.is_none()
                        && !block
                            .instructions
                            .iter()
                            .any(|(op, _)| matches!(op, IROp::Ret(_)))
                    {
                        block
                            .instructions
                            .push((IROp::Ret(None), "ret".to_string()));
                    }
                    ir_func.blocks.push(block);

                    for extra_block in &self.current_blocks {
                        ir_func.blocks.push(extra_block.clone());
                    }
                }

                self.module.functions.push(ir_func);
                self.current_function = None;
                self.current_blocks = Vec::new();
                IRValue::Constant(IRConstant::Int(0))
            }

            ASTNode::Entity(decl) => {
                let mut fields: Vec<Type> = Vec::new();

                if let Some(ref parent_name) = decl.parent {
                    if let Some(parent_fields) = self.module.structs.get(parent_name) {
                        fields.extend(parent_fields.clone());
                    }
                }

                for field in &decl.fields {
                    fields.push(field.field_type.clone());
                }

                self.module.structs.insert(decl.name.clone(), fields);

                for method in &decl.methods {
                    self.visit_node(&ASTNode::Function(method.clone()));
                }
                IRValue::Constant(IRConstant::Int(0))
            }

            ASTNode::Struct(decl) => {
                let fields: Vec<Type> = decl.fields.iter().map(|f| f.field_type.clone()).collect();
                self.module.structs.insert(decl.name.clone(), fields);
                IRValue::Constant(IRConstant::Int(0))
            }

            ASTNode::Trait(_) => IRValue::Constant(IRConstant::Int(0)),

            ASTNode::Contract(_) => IRValue::Constant(IRConstant::Int(0)),

            ASTNode::Enum(_) => IRValue::Constant(IRConstant::Int(0)),

            ASTNode::Impl(_) => {
                // Skip impl for now - methods are handled separately
                IRValue::Constant(IRConstant::Int(0))
            }

            ASTNode::Module(module) => {
                for item in &module.items {
                    self.visit_node(item);
                }
                IRValue::Constant(IRConstant::Int(0))
            }

            ASTNode::Static(decl) => {
                // Handle static/global variables
                let val = self.get_operand_value(
                    &decl.value,
                    &mut IRBlock {
                        label: "static".to_string(),
                        instructions: Vec::new(),
                    },
                );

                // Add global to module - handle all constant types
                let global_val = match &val {
                    IRValue::Constant(IRConstant::Int(n)) => Some(IRConstant::Int(*n)),
                    IRValue::Constant(IRConstant::Float(f)) => Some(IRConstant::Float(*f)),
                    IRValue::Constant(IRConstant::Bool(b)) => Some(IRConstant::Bool(*b)),
                    IRValue::Constant(IRConstant::String(s)) => Some(IRConstant::String(s.clone())),
                    _ => None,
                };

                if let Some(gv) = global_val {
                    self.module.globals.insert(decl.name.clone(), gv);
                }

                IRValue::Constant(IRConstant::Int(0))
            }

            // Handle const declarations (constexpr)
            ASTNode::Const(decl) => {
                let val = self.get_operand_value(
                    &decl.value,
                    &mut IRBlock {
                        label: "const".to_string(),
                        instructions: Vec::new(),
                    },
                );

                let const_val = match &val {
                    IRValue::Constant(IRConstant::Int(n)) => Some(IRConstant::Int(*n)),
                    IRValue::Constant(IRConstant::Float(f)) => Some(IRConstant::Float(*f)),
                    IRValue::Constant(IRConstant::Bool(b)) => Some(IRConstant::Bool(*b)),
                    IRValue::Constant(IRConstant::String(s)) => Some(IRConstant::String(s.clone())),
                    _ => None,
                };

                if let Some(cv) = const_val {
                    self.module.globals.insert(decl.name.clone(), cv);
                }

                IRValue::Constant(IRConstant::Int(0))
            }

            // Handle Match in expression context
            ASTNode::Match(match_stmt) => {
                // Skip match in expression context for now - handled in statement context
                IRValue::Constant(IRConstant::Int(0))
            }

            _ => IRValue::Constant(IRConstant::Int(0)),
        }
    }

    fn visit_statement(&mut self, block: &mut IRBlock, node: &ASTNode) {
        match node {
            ASTNode::Let {
                name,
                value,
                var_type,
                is_mut: _,
            } => {
                // Handle match expression specially - get the last arm's value
                if let ASTNode::Match(match_stmt) = value.as_ref() {
                    // Evaluate match and get result
                    let result_val = self.get_match_result(block, match_stmt);

                    // Register the variable
                    let var_type = var_type.clone().unwrap_or(Type::Int64);
                    self.allocated_vars.insert(name.clone(), var_type.clone());

                    // Allocate space
                    block
                        .instructions
                        .push((IROp::Alloca(var_type.clone()), name.clone()));

                    // Store the match result
                    block.instructions.push((
                        IROp::Store(result_val, IRValue::Local(name.clone())),
                        format!("store.{}", name),
                    ));

                    return;
                }

                let val = self.get_operand_value(value, block);
                let var_type = match var_type {
                    Some(t) => t.clone(),
                    None => self.infer_type_from_value(&val),
                };

                // Generate unique name for variable (to support shadowing)
                let unique_name = format!("{}.{}", name, self.var_counter);
                self.var_counter += 1;

                // Store mapping from original name to unique name
                self.var_name_map.insert(name.clone(), unique_name.clone());

                // Register the variable with unique name
                self.allocated_vars
                    .insert(unique_name.clone(), var_type.clone());

                // Allocate space using the unique name
                block
                    .instructions
                    .push((IROp::Alloca(var_type.clone()), unique_name.clone()));

                // Store the value
                block.instructions.push((
                    IROp::Store(val, IRValue::Local(unique_name.clone())),
                    format!("store.{}", unique_name),
                ));
            }

            ASTNode::Return(expr) => {
                if let Some(e) = expr {
                    let ast_node = e.as_ref();
                    let val = if let ASTNode::Expr(exp) = ast_node {
                        self.visit_expr_block(exp, block)
                    } else {
                        self.visit_node(ast_node)
                    };
                    block
                        .instructions
                        .push((IROp::Ret(Some(val)), "ret".to_string()));
                } else {
                    block
                        .instructions
                        .push((IROp::Ret(None), "ret".to_string()));
                }
            }

            ASTNode::Expr(expr) => {
                self.visit_expr_block(expr, block);
            }

            ASTNode::Match(match_stmt) => {
                self.visit_match(block, match_stmt);
            }

            _ => {}
        }
    }

    fn visit_match(&mut self, block: &mut IRBlock, match_stmt: &MatchStmt) {
        let matched_val = self.get_operand_value(&match_stmt.expr, block);

        let mut arm_blocks: Vec<IRBlock> = Vec::new();
        let mut arm_values: Vec<IRValue> = Vec::new();
        let mut default_block: Option<String> = None;

        for (i, arm) in match_stmt.arms.iter().enumerate() {
            let pattern = &arm.pattern;
            match pattern {
                Pattern::Literal(lit) => {
                    let pattern_val = self.get_operand_value(lit, block);
                    let cmp_result = format!("cmp.{}", i);
                    block.instructions.push((
                        IROp::Equal(matched_val.clone(), pattern_val),
                        cmp_result.clone(),
                    ));

                    let arm_block_label = self.new_block_label();
                    let mut arm_block = IRBlock {
                        label: arm_block_label.clone(),
                        instructions: Vec::new(),
                    };

                    let arm_val = self.get_operand_value(&arm.body, &mut arm_block);
                    arm_values.push(arm_val);
                    arm_block
                        .instructions
                        .push((IROp::Br("match_end".to_string()), "br_end".to_string()));
                    arm_blocks.push(arm_block);

                    let next_check = if i + 1 < match_stmt.arms.len() {
                        let next_label = self.new_block_label();
                        block.instructions.push((
                            IROp::CondBr(
                                IRValue::Register(block.instructions.len()),
                                arm_block_label.clone(),
                                next_label.clone(),
                            ),
                            format!("cond.{}", i),
                        ));
                        next_label
                    } else {
                        block.instructions.push((
                            IROp::CondBr(
                                IRValue::Register(block.instructions.len()),
                                arm_block_label.clone(),
                                "match_end".to_string(),
                            ),
                            format!("cond.{}", i),
                        ));
                        "match_end".to_string()
                    };

                    if i + 1 < match_stmt.arms.len() {
                        let next_block = IRBlock {
                            label: next_check,
                            instructions: Vec::new(),
                        };
                        let _ = self.add_block(next_block);
                    }
                }
                Pattern::Wildcard => {
                    let arm_val = self.get_operand_value(&arm.body, block);
                    arm_values.push(arm_val);
                    default_block = Some("match_end".to_string());
                }
                _ => {
                    let arm_val = self.get_operand_value(&arm.body, block);
                    arm_values.push(arm_val);
                }
            }
        }

        for arm_block in arm_blocks {
            self.add_block(arm_block);
        }

        let end_label = self.new_block_label();
        let mut end_block = IRBlock {
            label: end_label,
            instructions: Vec::new(),
        };
        self.add_block(end_block);
    }

    fn get_match_result(&mut self, block: &mut IRBlock, match_stmt: &MatchStmt) -> IRValue {
        let matched_val = self.get_operand_value(&match_stmt.expr, block);

        let mut result_val = IRValue::Constant(IRConstant::Int(-1));
        let mut last_cmp_name: Option<String> = None;

        for (i, arm) in match_stmt.arms.iter().enumerate() {
            let pattern = &arm.pattern;
            match pattern {
                Pattern::Literal(lit) => {
                    let pattern_val = self.get_operand_value(lit, block);
                    let cmp_name = format!("match_cmp.{}", i);
                    block.instructions.push((
                        IROp::Equal(matched_val.clone(), pattern_val),
                        cmp_name.clone(),
                    ));
                    self.temp_types.insert(cmp_name.clone(), Type::Bool);
                    last_cmp_name = Some(cmp_name.clone());

                    let arm_val = self.get_operand_value(&arm.body, block);

                    let select_name = format!("match_select.{}", i);
                    block.instructions.push((
                        IROp::Select(
                            IRValue::Local(cmp_name.clone()),
                            arm_val.clone(),
                            result_val.clone(),
                        ),
                        select_name.clone(),
                    ));
                    result_val = IRValue::Local(select_name.clone());
                    self.temp_types.insert(select_name.clone(), Type::Int64);
                }
                Pattern::Wildcard => {
                    let arm_val = self.get_operand_value(&arm.body, block);
                    let wildcard_result = if let Some(ref cmp) = last_cmp_name {
                        let select_name = format!("match_select.{}", i);
                        block.instructions.push((
                            IROp::Select(
                                IRValue::Local(cmp.clone()),
                                result_val.clone(),
                                arm_val.clone(),
                            ),
                            select_name.clone(),
                        ));
                        IRValue::Local(select_name.clone())
                    } else {
                        arm_val
                    };
                    result_val = wildcard_result;
                }
                _ => {}
            }
        }

        result_val
    }

    fn get_operand_value(&mut self, node: &ASTNode, block: &mut IRBlock) -> IRValue {
        if let ASTNode::Expr(e) = node {
            // Check if it's an identifier that's a local variable or global
            if let Expr::Identifier(name) = e {
                // Check globals first (includes const)
                if self.module.globals.contains_key(name) {
                    let load_name = format!("g.{}.{}", name, self.global_load_counter);
                    self.global_load_counter += 1;
                    block
                        .instructions
                        .push((IROp::Load(IRValue::Global(name.clone())), load_name.clone()));
                    return IRValue::Local(load_name);
                }
                // Check local variables - first check var_name_map for shadowed vars
                if let Some(unique_name) = self.var_name_map.get(name) {
                    // Function parameters are values, not pointers - use directly
                    if self.fn_params.contains(name) {
                        return IRValue::Local(name.clone());
                    }
                    // For local variables, pass the variable address
                    return IRValue::Local(unique_name.clone());
                }
                // Fallback for old-style variables
                if self.allocated_vars.contains_key(name) {
                    // Function parameters are values, not pointers - use directly
                    if self.fn_params.contains(name) {
                        return IRValue::Local(name.clone());
                    }
                    // For local variables, pass the variable address
                    // Codegen will load it if needed
                    return IRValue::Local(name.clone());
                }
            }
            // Otherwise, evaluate the expression
            return self.visit_expr_block(e, block);
        }
        IRValue::Null
    }

    fn infer_type_from_value(&self, val: &IRValue) -> Type {
        match val {
            IRValue::Constant(IRConstant::Int(_)) => Type::Int64,
            IRValue::Constant(IRConstant::Float(_)) => Type::Float64,
            IRValue::Constant(IRConstant::Bool(_)) => Type::Bool,
            IRValue::Constant(IRConstant::String(_)) => Type::Pointer(Box::new(Type::Int8)),
            IRValue::Constant(IRConstant::Null) => Type::Pointer(Box::new(Type::Void)),
            IRValue::Global(name) if name.starts_with("str.") => {
                Type::Pointer(Box::new(Type::Int8))
            }
            IRValue::Local(name) => {
                if let Some(ty) = self.allocated_vars.get(name) {
                    ty.clone()
                } else if let Some(ty) = self.temp_types.get(name) {
                    ty.clone()
                } else {
                    Type::Int64
                }
            }
            _ => Type::Int64,
        }
    }

    fn visit_expr_block(&mut self, expr: &Expr, block: &mut IRBlock) -> IRValue {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(n) => IRValue::Constant(IRConstant::Int(*n as i64)),
                Literal::Float(f) => IRValue::Constant(IRConstant::Float(*f)),
                Literal::Bool(b) => IRValue::Constant(IRConstant::Bool(*b)),
                Literal::Char(c) => IRValue::Constant(IRConstant::Int(*c as i64)),
                Literal::Str(s) => {
                    let name = self.new_string(s);
                    IRValue::Global(name)
                }
                Literal::Null => IRValue::Constant(IRConstant::Null),
            },

            Expr::Identifier(name) => {
                // Check if this is a function parameter - use directly without loading
                if self.fn_params.contains(name) {
                    return IRValue::Local(name.clone());
                }
                // Check if this is a global variable FIRST (before local vars)
                if self.module.globals.contains_key(name) {
                    // For global variables, load from global with unique name
                    let load_name = format!("g.{}.{}", name, self.global_load_counter);
                    self.global_load_counter += 1;
                    block
                        .instructions
                        .push((IROp::Load(IRValue::Global(name.clone())), load_name.clone()));
                    // Return the loaded value
                    IRValue::Local(load_name)
                } else if let Some(unique_name) = self.var_name_map.get(name) {
                    // Check if this is a local variable with a mapped name
                    // Load from the variable
                    let load_name = format!("l.{}", unique_name);
                    block.instructions.push((
                        IROp::Load(IRValue::Local(unique_name.clone())),
                        load_name.clone(),
                    ));
                    // Return the loaded value with proper name
                    IRValue::Local(load_name)
                } else if self.allocated_vars.contains_key(name) {
                    // Check if this is a local variable (allocated)
                    // Load from the variable
                    let load_name = format!("l.{}", name);
                    block
                        .instructions
                        .push((IROp::Load(IRValue::Local(name.clone())), load_name.clone()));
                    // Return the loaded value with proper name
                    IRValue::Local(load_name)
                } else {
                    // Fallback - treat as local
                    IRValue::Local(name.clone())
                }
            }

            Expr::Binary(op, left, right) => {
                // Get left operand value
                let left_val = self.get_operand_value(left, block);

                // Get right operand value
                let right_val = self.get_operand_value(right, block);

                // Infer operand types to determine if we need float operations
                let left_type = self.infer_type_from_value(&left_val);
                let right_type = self.infer_type_from_value(&right_val);
                let is_float = matches!(left_type, Type::Float64 | Type::Float32)
                    || matches!(right_type, Type::Float64 | Type::Float32);

                let irop = match op {
                    BinaryOp::Add => {
                        if is_float {
                            IROp::FAdd(left_val.clone(), right_val.clone())
                        } else {
                            IROp::Add(left_val.clone(), right_val.clone())
                        }
                    }
                    BinaryOp::Sub => {
                        if is_float {
                            IROp::FSub(left_val.clone(), right_val.clone())
                        } else {
                            IROp::Sub(left_val.clone(), right_val.clone())
                        }
                    }
                    BinaryOp::Mul => {
                        if is_float {
                            IROp::FMul(left_val.clone(), right_val.clone())
                        } else {
                            IROp::Mul(left_val.clone(), right_val.clone())
                        }
                    }
                    BinaryOp::Div => {
                        if is_float {
                            IROp::FDiv(left_val.clone(), right_val.clone())
                        } else {
                            IROp::Div(left_val.clone(), right_val.clone())
                        }
                    }
                    BinaryOp::Mod => IROp::Mod(left_val.clone(), right_val.clone()),
                    BinaryOp::Less => IROp::Less(left_val.clone(), right_val.clone()),
                    BinaryOp::Greater => IROp::Greater(left_val.clone(), right_val.clone()),
                    BinaryOp::LessEq => IROp::LessEqual(left_val.clone(), right_val.clone()),
                    BinaryOp::GreaterEq => IROp::GreaterEqual(left_val.clone(), right_val.clone()),
                    BinaryOp::Equal => IROp::Equal(left_val.clone(), right_val.clone()),
                    BinaryOp::NotEqual => IROp::NotEqual(left_val.clone(), right_val.clone()),
                    _ => IROp::Add(left_val.clone(), right_val.clone()),
                };

                let result_name = format!("tmp.{}", block.instructions.len());
                block.instructions.push((irop, result_name.clone()));

                let result_type = if is_float { Type::Float64 } else { Type::Int64 };
                self.temp_types.insert(result_name.clone(), result_type);

                IRValue::Local(result_name)
            }

            Expr::Call(func, args) => {
                if let ASTNode::Expr(Expr::Identifier(func_name)) = func.as_ref() {
                    let mut ir_args: Vec<IRValue> = Vec::new();
                    for arg in args {
                        // Use get_operand_value to properly handle variables
                        let arg_val = self.get_operand_value(arg, block);
                        ir_args.push(arg_val);
                    }
                    let call_result_name = format!("call.{}", block.instructions.len());
                    block.instructions.push((
                        IROp::Call(func_name.clone(), ir_args),
                        call_result_name.clone(),
                    ));
                    IRValue::Local(call_result_name)
                } else {
                    IRValue::Null
                }
            }
            Expr::FieldAccess(obj, _field_name) => {
                // Handle field access - for now just evaluate the object and return Null
                // A full implementation would compute field offset
                self.get_operand_value(obj, block)
            }
            Expr::MethodCall(obj, method_name, args) => {
                // Handle method call - evaluate the object first
                self.get_operand_value(obj, block);

                // Evaluate arguments
                let mut ir_args: Vec<IRValue> = Vec::new();
                for arg in args {
                    let arg_val = self.get_operand_value(arg, block);
                    ir_args.push(arg_val);
                }

                // Generate method call name (e.g., "Dog.bark")
                let type_name = if let ASTNode::Expr(Expr::Identifier(id)) = obj.as_ref() {
                    id.clone()
                } else {
                    "obj".to_string()
                };
                let method_call_name = format!("{}.{}", type_name, method_name);

                // Generate actual call instruction with proper result name
                let call_result_name = format!("call.{}", block.instructions.len());
                block.instructions.push((
                    IROp::Call(method_call_name, ir_args),
                    call_result_name.clone(),
                ));
                IRValue::Local(call_result_name)
            }
            Expr::StaticCall(_obj, _type_name, args) => {
                // Handle static method call - evaluate arguments
                let mut ir_args: Vec<IRValue> = Vec::new();
                for arg in args {
                    let arg_val = self.get_operand_value(arg, block);
                    ir_args.push(arg_val);
                }

                // Generate static call instruction with proper result name
                let call_result_name = format!("call.{}", block.instructions.len());
                block.instructions.push((
                    IROp::Call(_type_name.clone(), ir_args),
                    call_result_name.clone(),
                ));
                IRValue::Local(call_result_name)
            }
            Expr::StructLiteral(_name, fields) => {
                // Evaluate all field values
                for field in fields {
                    self.get_operand_value(&field.value, block);
                }
                IRValue::Null
            }
            Expr::Tuple(elements) => {
                // Simplified tuple implementation:
                // Evaluate each element and return the last one's value
                // This is a simplification - proper tuples need struct support

                let mut last_value: IRValue = IRValue::Constant(IRConstant::Int(0));

                for elem in elements.iter() {
                    last_value = self.get_operand_value(elem, block);
                }

                last_value
            }
            Expr::TupleIndex(tuple_expr, index) => {
                // Get the tuple value
                let tuple_val = self.get_operand_value(tuple_expr, block);

                // Generate a proper instruction for tuple index access
                // For now, we treat tuples as i64 values and just return the value
                // A full implementation would compute element offset
                let result_name = format!("tuple_idx.{}", block.instructions.len());
                block.instructions.push((
                    IROp::Add(tuple_val.clone(), IRValue::Constant(IRConstant::Int(0))),
                    result_name.clone(),
                ));
                IRValue::Local(result_name)
            }
            Expr::ArrayLiteral(elements) => {
                // For array literals, evaluate each element
                let mut last_value = IRValue::Constant(IRConstant::Int(0));
                for elem in elements.iter() {
                    last_value = self.get_operand_value(elem, block);
                }
                // Return the last value (simplification)
                last_value
            }
            Expr::Index(obj, index_expr) => {
                // Array/slice indexing - evaluate both
                let _ = self.get_operand_value(obj, block);
                let index_val = self.get_operand_value(index_expr, block);
                // Return the index value (simplification)
                index_val
            }
            Expr::EnumVariant(_, _, _) => IRValue::Null,
            Expr::Try(_, _, _) => IRValue::Null,
            Expr::Throw(_) => IRValue::Null,
            Expr::Borrow(_, _) => IRValue::Null,
            Expr::Move(_) => IRValue::Null,
            Expr::Closure(_) => IRValue::Null,
            _ => IRValue::Null,
        }
    }
}

pub fn generate_ir(ast: &ASTNode) -> IRModule {
    let generator = IRGenerator::new();
    generator.generate(ast)
}
