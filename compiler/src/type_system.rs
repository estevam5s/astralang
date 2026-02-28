//! Módulo de Verificação de Tipos Completo
//!
//! Inferência de tipos, unificação, type bounds para generics

use crate::ast::*;
use crate::CompileError;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub struct TypeVariable(pub usize);

#[derive(Clone, Debug, PartialEq)]
pub enum TypeConstraint {
    Equals(Type),
    Implements(Type, String),
    HasField(Type, String),
}

pub struct TypeEnvironment {
    pub types: HashMap<String, Type>,
    pub type_vars: HashMap<usize, Type>,
    pub constraints: Vec<TypeConstraint>,
    pub next_var: usize,
    pub generics: HashMap<String, Vec<String>>,
}

impl TypeEnvironment {
    pub fn new() -> Self {
        let mut types = HashMap::new();

        types.insert("i8".to_string(), Type::Int8);
        types.insert("i16".to_string(), Type::Int16);
        types.insert("i32".to_string(), Type::Int32);
        types.insert("i64".to_string(), Type::Int64);
        types.insert("i128".to_string(), Type::Int128);
        types.insert("u8".to_string(), Type::UInt8);
        types.insert("u16".to_string(), Type::UInt16);
        types.insert("u32".to_string(), Type::UInt32);
        types.insert("u64".to_string(), Type::UInt64);
        types.insert("u128".to_string(), Type::UInt128);
        types.insert("f32".to_string(), Type::Float32);
        types.insert("f64".to_string(), Type::Float64);
        types.insert("bool".to_string(), Type::Bool);
        types.insert("char".to_string(), Type::Char);
        types.insert("str".to_string(), Type::Str);
        types.insert("String".to_string(), Type::String);
        types.insert("void".to_string(), Type::Void);

        Self {
            types,
            type_vars: HashMap::new(),
            constraints: Vec::new(),
            next_var: 0,
            generics: HashMap::new(),
        }
    }

    pub fn new_type_var(&mut self) -> Type {
        let var = self.next_var;
        self.next_var += 1;
        Type::TypeVar(var)
    }

    pub fn substitute(&self, t: &Type) -> Type {
        match t {
            Type::TypeVar(tv) => self
                .type_vars
                .get(&tv)
                .cloned()
                .unwrap_or_else(|| t.clone()),
            Type::Array(elem, size) => Type::Array(Box::new(self.substitute(elem)), *size),
            Type::Slice(elem) => Type::Slice(Box::new(self.substitute(elem))),
            Type::Pointer(elem) => Type::Pointer(Box::new(self.substitute(elem))),
            Type::Reference(elem) => Type::Reference(Box::new(self.substitute(elem))),
            Type::Function(ret, args) => Type::Function(
                Box::new(self.substitute(ret)),
                args.iter().map(|a| self.substitute(a)).collect(),
            ),
            Type::Tuple(types) => Type::Tuple(types.iter().map(|t| self.substitute(t)).collect()),
            Type::Generic(name, args) => Type::Generic(
                name.clone(),
                args.iter().map(|a| self.substitute(a)).collect(),
            ),
            _ => t.clone(),
        }
    }

    fn are_compatible_numeric(&self, t1: &Type, t2: &Type) -> bool {
        // All integer types are compatible with each other
        let int_types = [
            Type::Int8,
            Type::Int16,
            Type::Int32,
            Type::Int64,
            Type::Int128,
            Type::UInt8,
            Type::UInt16,
            Type::UInt32,
            Type::UInt64,
            Type::UInt128,
        ];

        // All float types are compatible with each other
        let float_types = [Type::Float32, Type::Float64];

        // Check if both are integers
        if int_types.contains(t1) && int_types.contains(t2) {
            return true;
        }

        // Check if both are floats
        if float_types.contains(t1) && float_types.contains(t2) {
            return true;
        }

        // Integers and floats are compatible (for numeric operations)
        let all_numeric: Vec<Type> = int_types
            .iter()
            .chain(float_types.iter())
            .cloned()
            .collect();
        if all_numeric.contains(t1) && all_numeric.contains(t2) {
            return true;
        }

        false
    }

    pub fn unify(&mut self, t1: &Type, t2: &Type) -> Result<(), String> {
        let t1 = self.substitute(t1);
        let t2 = self.substitute(t2);

        if t1 == t2 {
            return Ok(());
        }

        // Allow numeric type conversions (widening)
        if self.are_compatible_numeric(&t1, &t2) {
            return Ok(());
        }

        match (&t1, &t2) {
            (Type::TypeVar(tv), _) => {
                self.type_vars.insert(*tv, t2.clone());
                Ok(())
            }
            (_, Type::TypeVar(tv)) => {
                self.type_vars.insert(*tv, t1.clone());
                Ok(())
            }
            (Type::Array(e1, s1), Type::Array(e2, s2)) => {
                self.unify(e1, e2)?;
                if s1 != s2 {
                    return Err(format!("Array size mismatch: {:?} vs {:?}", s1, s2));
                }
                Ok(())
            }
            (Type::Slice(e1), Type::Slice(e2)) => self.unify(e1, e2),
            (Type::Pointer(e1), Type::Pointer(e2)) => self.unify(e1, e2),
            (Type::Reference(e1), Type::Reference(e2)) => self.unify(e1, e2),
            (Type::Function(r1, a1), Type::Function(r2, a2)) => {
                if a1.len() != a2.len() {
                    return Err("Function arity mismatch".to_string());
                }
                self.unify(r1, r2)?;
                for (p1, p2) in a1.iter().zip(a2.iter()) {
                    self.unify(p1, p2)?;
                }
                Ok(())
            }
            (Type::Tuple(t1s), Type::Tuple(t2s)) => {
                if t1s.len() != t2s.len() {
                    return Err("Tuple arity mismatch".to_string());
                }
                for (e1, e2) in t1s.iter().zip(t2s.iter()) {
                    self.unify(e1, e2)?;
                }
                Ok(())
            }
            (Type::Generic(n1, a1), Type::Generic(n2, a2)) => {
                if n1 != n2 {
                    return Err(format!("Type name mismatch: {} vs {}", n1, n2));
                }
                for (e1, e2) in a1.iter().zip(a2.iter()) {
                    self.unify(e1, e2)?;
                }
                Ok(())
            }
            (Type::Named(n1), Type::Named(n2)) => {
                if n1 == n2 {
                    Ok(())
                } else {
                    Err(format!("Type mismatch: {} vs {}", n1, n2))
                }
            }
            _ => {
                if self.types_compatible(&t1, &t2) {
                    Ok(())
                } else {
                    Err(format!("Cannot unify {} with {}", t1, t2))
                }
            }
        }
    }

    fn types_compatible(&self, t1: &Type, t2: &Type) -> bool {
        match (t1, t2) {
            (Type::Int8, Type::Int8) => true,
            (Type::Int16, Type::Int16) => true,
            (Type::Int32, Type::Int32) => true,
            (Type::Int64, Type::Int64) => true,
            (Type::Int128, Type::Int128) => true,
            (Type::UInt8, Type::UInt8) => true,
            (Type::UInt16, Type::UInt16) => true,
            (Type::UInt32, Type::UInt32) => true,
            (Type::UInt64, Type::UInt64) => true,
            (Type::UInt128, Type::UInt128) => true,
            (Type::Float32, Type::Float32) => true,
            (Type::Float64, Type::Float64) => true,
            (Type::Bool, Type::Bool) => true,
            (Type::Char, Type::Char) => true,
            (Type::Str, Type::Str) => true,
            (Type::String, Type::String) => true,
            (Type::Str, Type::String) => true,
            (Type::String, Type::Str) => true,
            (Type::Void, Type::Void) => true,
            (Type::Never, _) => true,
            (_, Type::Never) => true,
            (Type::Named(n1), Type::Named(n2)) => n1 == n2,
            _ => false,
        }
    }

    pub fn register_generic(&mut self, name: &str, params: Vec<String>) {
        self.generics.insert(name.to_string(), params);
    }

    pub fn instantiate_generic(&self, name: &str) -> Type {
        if let Some(params) = self.generics.get(name) {
            let args: Vec<Type> = params.iter().map(|_| Type::TypeVar(0)).collect();
            Type::Generic(name.to_string(), args)
        } else {
            Type::Named(name.to_string())
        }
    }

    pub fn validate_trait_bound(&self, type_: &Type, bound: &TypeBound) -> Result<(), String> {
        match bound {
            TypeBound::Sized => {
                if matches!(type_, Type::Function(_, _) | Type::Never) {
                    return Err("Function types and Never type cannot be sized".to_string());
                }
                Ok(())
            }
            TypeBound::Clone => {
                if !self.type_has_trait(type_, "Clone") && !self.is_primitive_copyable(type_) {
                    return Err(format!("Type {} does not implement Clone", type_));
                }
                Ok(())
            }
            TypeBound::Copy => {
                if !self.type_has_trait(type_, "Copy") && !self.is_primitive_copyable(type_) {
                    return Err(format!("Type {} does not implement Copy", type_));
                }
                Ok(())
            }
            TypeBound::Default => {
                if !self.type_has_trait(type_, "Default") && !self.has_default_value(type_) {
                    return Err(format!("Type {} does not implement Default", type_));
                }
                Ok(())
            }
            TypeBound::Debug
            | TypeBound::Display
            | TypeBound::PartialEq
            | TypeBound::Eq
            | TypeBound::Hash => {
                if !self.type_has_trait(
                    type_,
                    &format!("{:?}", bound).split(':').next().unwrap_or(""),
                ) {
                    return Err(format!("Type {} does not implement {:?}", type_, bound));
                }
                Ok(())
            }
            TypeBound::Send | TypeBound::Sync => Ok(()),
            TypeBound::Into(target) => {
                if self.can_convert_to(type_, target) {
                    Ok(())
                } else {
                    Err(format!("Type {} cannot be converted to {}", type_, target))
                }
            }
            TypeBound::Implements(trait_name) => {
                if self.type_has_trait(type_, trait_name) {
                    Ok(())
                } else {
                    Err(format!("Type {} does not implement {}", type_, trait_name))
                }
            }
            TypeBound::Lifetime(_) => Ok(()),
        }
    }

    fn is_primitive_copyable(&self, type_: &Type) -> bool {
        matches!(
            type_,
            Type::Int8
                | Type::Int16
                | Type::Int32
                | Type::Int64
                | Type::Int128
                | Type::UInt8
                | Type::UInt16
                | Type::UInt32
                | Type::UInt64
                | Type::UInt128
                | Type::Float32
                | Type::Float64
                | Type::Bool
                | Type::Char
        )
    }

    fn has_default_value(&self, type_: &Type) -> bool {
        matches!(
            type_,
            Type::Int8
                | Type::Int16
                | Type::Int32
                | Type::Int64
                | Type::Int128
                | Type::UInt8
                | Type::UInt16
                | Type::UInt32
                | Type::UInt64
                | Type::UInt128
                | Type::Float32
                | Type::Float64
                | Type::Bool
                | Type::Char
        )
    }

    fn can_convert_to(&self, from: &Type, to: &Type) -> bool {
        match (from, to) {
            (Type::Int8, Type::Int16)
            | (Type::Int8, Type::Int32)
            | (Type::Int8, Type::Int64)
            | (Type::Int8, Type::Int128)
            | (Type::Int8, Type::UInt8)
            | (Type::Int8, Type::UInt16)
            | (Type::Int8, Type::UInt32)
            | (Type::Int8, Type::UInt64)
            | (Type::Int8, Type::UInt128)
            | (Type::Int8, Type::Float32)
            | (Type::Int8, Type::Float64) => true,
            (Type::Int32, Type::Int64)
            | (Type::Int32, Type::Int128)
            | (Type::Int32, Type::UInt32)
            | (Type::Int32, Type::UInt64)
            | (Type::Int32, Type::UInt128)
            | (Type::Int32, Type::Float32)
            | (Type::Int32, Type::Float64) => true,
            (Type::Float32, Type::Float64) => true,
            _ => false,
        }
    }

    fn type_has_trait(&self, type_: &Type, trait_name: &str) -> bool {
        if let Some(primitives) = self.implicit_traits_for_type(type_) {
            return primitives.iter().any(|&t| t == trait_name);
        }
        false
    }

    fn implicit_traits_for_type(&self, type_: &Type) -> Option<Vec<&'static str>> {
        match type_ {
            Type::Int8
            | Type::Int16
            | Type::Int32
            | Type::Int64
            | Type::Int128
            | Type::UInt8
            | Type::UInt16
            | Type::UInt32
            | Type::UInt64
            | Type::UInt128
            | Type::Float32
            | Type::Float64
            | Type::Bool
            | Type::Char => Some(vec![
                "Copy",
                "Clone",
                "Default",
                "Sized",
                "Debug",
                "Display",
                "PartialEq",
                "Eq",
                "Hash",
                "Send",
                "Sync",
            ]),
            Type::Str | Type::String => Some(vec![
                "Clone",
                "Sized",
                "Debug",
                "Display",
                "PartialEq",
                "Eq",
                "Hash",
                "Send",
                "Sync",
            ]),
            Type::Reference(_) | Type::Pointer(_) => Some(vec!["Sized", "Send", "Sync"]),
            _ => None,
        }
    }
}

pub struct TypeChecker {
    errors: Vec<CompileError>,
    env: TypeEnvironment,
    current_function: Option<String>,
    expected_return: Option<Type>,
    in_loop: bool,
    function_signatures: HashMap<String, (Vec<Type>, Option<Type>)>,
    struct_fields: HashMap<String, Vec<(String, Type)>>,
    trait_methods: HashMap<String, HashSet<String>>,
}

impl TypeChecker {
    pub fn new() -> Self {
        Self {
            errors: Vec::new(),
            env: TypeEnvironment::new(),
            current_function: None,
            expected_return: None,
            in_loop: false,
            function_signatures: HashMap::new(),
            struct_fields: HashMap::new(),
            trait_methods: HashMap::new(),
        }
    }

    pub fn check(&mut self, ast: &ASTNode) -> Result<ASTNode, CompileError> {
        self.collect_declarations(ast)?;
        self.validate_node(ast)?;

        if !self.errors.is_empty() {
            return Err(self.errors.remove(0));
        }

        Ok(ast.clone())
    }

    fn add_error(&mut self, message: String, line: usize, column: usize) {
        self.errors.push(CompileError {
            message,
            line,
            column,
            filename: String::new(),
        });
    }

    fn is_numeric_type(&self, t: &Type) -> bool {
        matches!(
            t,
            Type::Int8
                | Type::Int16
                | Type::Int32
                | Type::Int64
                | Type::Int128
                | Type::UInt8
                | Type::UInt16
                | Type::UInt32
                | Type::UInt64
                | Type::UInt128
                | Type::Float32
                | Type::Float64
        )
    }

    fn are_both_numeric(&self, t1: &Type, t2: &Type) -> bool {
        self.is_numeric_type(t1) && self.is_numeric_type(t2)
    }

    fn types_compatible(&self, t1: &Type, t2: &Type) -> bool {
        if t1 == t2 {
            return true;
        }
        // Allow numeric conversions
        if self.are_both_numeric(t1, t2) {
            return true;
        }
        // Allow void to be compatible with anything
        if matches!(t1, Type::Void) || matches!(t2, Type::Void) {
            return true;
        }
        // Allow Never type to be compatible
        if matches!(t1, Type::Never) || matches!(t2, Type::Never) {
            return true;
        }
        false
    }

    fn collect_declarations(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        match node {
            ASTNode::Program(decls) => {
                for decl in decls {
                    self.collect_declarations(decl)?;
                }
            }
            ASTNode::Function(func) => {
                let params: Vec<Type> = func.params.iter().map(|p| p.param_type.clone()).collect();
                self.function_signatures
                    .insert(func.name.clone(), (params, func.return_type.clone()));
            }
            ASTNode::Struct(decl) => {
                let fields: Vec<(String, Type)> = decl
                    .fields
                    .iter()
                    .map(|f| (f.name.clone(), f.field_type.clone()))
                    .collect();
                self.struct_fields.insert(decl.name.clone(), fields);
            }
            ASTNode::Entity(decl) => {
                let mut fields: Vec<(String, Type)> = Vec::new();

                if let Some(ref parent_name) = decl.parent {
                    if let Some(parent_fields) = self.struct_fields.get(parent_name) {
                        fields.extend(parent_fields.clone());
                    }
                }

                for field in &decl.fields {
                    fields.push((field.name.clone(), field.field_type.clone()));
                }

                self.struct_fields.insert(decl.name.clone(), fields);
            }
            ASTNode::Contract(decl) => {
                let mut methods = HashSet::new();
                for method in &decl.methods {
                    methods.insert(method.name.clone());
                }
                self.trait_methods.insert(decl.name.clone(), methods);
            }
            ASTNode::Trait(decl) => {
                let mut methods = HashSet::new();
                for method in &decl.methods {
                    methods.insert(method.name.clone());
                }
                self.trait_methods.insert(decl.name.clone(), methods);
            }
            ASTNode::Module(module) => {
                for item in &module.items {
                    self.collect_declarations(item)?;
                }
            }
            ASTNode::Impl(decl) => {
                for method in &decl.methods {
                    self.collect_declarations(&ASTNode::Function(method.clone()))?;
                }
            }
            ASTNode::Static(decl) => {
                self.env
                    .types
                    .insert(decl.name.clone(), decl.var_type.clone());
            }
            _ => {}
        }
        Ok(())
    }

    fn infer_type(&mut self, node: &ASTNode) -> Type {
        match node {
            ASTNode::Expr(expr) => self.infer_expr(expr),
            ASTNode::Match(match_stmt) => {
                let _ = self.infer_node(&match_stmt.expr);

                let arm_types: Vec<Type> = match_stmt
                    .arms
                    .iter()
                    .map(|arm| self.infer_node(&arm.body))
                    .collect();

                if let Some(first) = arm_types.first() {
                    for arm_type in arm_types.iter().skip(1) {
                        let _ = self.env.unify(first, arm_type);
                    }
                    return first.clone();
                }

                Type::Void
            }
            ASTNode::Let {
                name: _,
                value,
                var_type,
                is_mut: _,
            } => {
                if let Some(t) = var_type {
                    let inferred = self.infer_node(value);
                    if let Err(e) = self.env.unify(&t, &inferred) {
                        self.add_error(e, 0, 0);
                    }
                    t.clone()
                } else {
                    self.infer_node(value)
                }
            }
            ASTNode::Return(expr) => {
                if let Some(e) = expr {
                    self.infer_node(e)
                } else {
                    Type::Void
                }
            }
            _ => Type::Void,
        }
    }

    fn infer_node(&mut self, node: &ASTNode) -> Type {
        self.infer_type(node)
    }

    fn infer_expr(&mut self, expr: &Expr) -> Type {
        match expr {
            Expr::Literal(lit) => match lit {
                Literal::Int(_) => Type::Int64,
                Literal::Float(_) => Type::Float64,
                Literal::Bool(_) => Type::Bool,
                Literal::Char(_) => Type::Char,
                Literal::Str(_) => Type::String,
                Literal::Null => Type::Str,
            },
            Expr::Identifier(name) => self
                .env
                .types
                .get(name)
                .cloned()
                .unwrap_or_else(|| Type::Named(name.clone())),
            Expr::Binary(op, left, right) => {
                let lt = self.infer_node(left);
                let rt = self.infer_node(right);

                match op {
                    BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => {
                        // Validate types are numeric
                        if !self.is_numeric_type(&lt) {
                            self.add_error(
                                format!("Cannot use type {} in arithmetic operation", lt),
                                0,
                                0,
                            );
                        }
                        if !self.is_numeric_type(&rt) {
                            self.add_error(
                                format!("Cannot use type {} in arithmetic operation", rt),
                                0,
                                0,
                            );
                        }
                        if lt == Type::Float64 || rt == Type::Float64 {
                            Type::Float64
                        } else if lt == Type::Float32 || rt == Type::Float32 {
                            Type::Float32
                        } else {
                            Type::Int64
                        }
                    }
                    BinaryOp::Mod | BinaryOp::Shl | BinaryOp::Shr => Type::Int64,
                    BinaryOp::And | BinaryOp::Or => {
                        // Validate both operands are bool for logical operations
                        if lt != Type::Bool {
                            self.add_error(
                                format!("Left operand of 'and'/'or' must be bool, got {}", lt),
                                0,
                                0,
                            );
                        }
                        if rt != Type::Bool {
                            self.add_error(
                                format!("Right operand of 'and'/'or' must be bool, got {}", rt),
                                0,
                                0,
                            );
                        }
                        Type::Bool
                    }
                    BinaryOp::Equal
                    | BinaryOp::NotEqual
                    | BinaryOp::Less
                    | BinaryOp::LessEq
                    | BinaryOp::Greater
                    | BinaryOp::GreaterEq => {
                        // Allow comparison between compatible types
                        if !self.types_compatible(&lt, &rt) && !self.are_both_numeric(&lt, &rt) {
                            self.add_error(format!("Cannot compare types {} and {}", lt, rt), 0, 0);
                        }
                        Type::Bool
                    }
                    _ => Type::Void,
                }
            }
            Expr::Unary(op, operand) => match op {
                UnaryOp::Neg => self.infer_node(operand),
                UnaryOp::Not => Type::Bool,
                UnaryOp::Deref => Type::Pointer(Box::new(Type::Void)),
                UnaryOp::Ref => Type::Reference(Box::new(self.infer_node(operand))),
                UnaryOp::MutRef => Type::Reference(Box::new(self.infer_node(operand))),
            },
            Expr::Call(func, args) => {
                if let ASTNode::Expr(Expr::Identifier(name)) = func.as_ref() {
                    if let Some((params, ret)) = self.function_signatures.get(name).cloned() {
                        let params = params.clone();
                        let ret = ret.clone();
                        for (arg, param) in args.iter().zip(params.iter()) {
                            let arg_type = self.infer_node(arg);
                            if let Err(e) = self.env.unify(param, &arg_type) {
                                self.add_error(e, 0, 0);
                            }
                        }
                        return ret.unwrap_or(Type::Void);
                    }
                }
                Type::Void
            }
            Expr::MethodCall(obj, method, _args) => {
                let obj_type = self.infer_node(obj);
                if let Type::Named(name) = obj_type {
                    if let Some(fields) = self.struct_fields.get(&name) {
                        for (field_name, field_type) in fields {
                            if field_name == method {
                                return field_type.clone();
                            }
                        }
                    }
                }
                Type::Void
            }
            Expr::FieldAccess(obj, field) => {
                let obj_type = self.infer_node(obj);
                if let Type::Named(name) = obj_type {
                    if let Some(fields) = self.struct_fields.get(&name) {
                        for (field_name, field_type) in fields {
                            if field_name == field {
                                return field_type.clone();
                            }
                        }
                    }
                }
                Type::Void
            }
            Expr::Index(obj, _) => {
                let obj_type = self.infer_node(obj);
                match obj_type {
                    Type::Array(elem, _) => *elem,
                    Type::Slice(elem) => *elem,
                    Type::String => Type::Char,
                    _ => Type::Void,
                }
            }
            Expr::Cast(_, to_type) => to_type.clone(),
            Expr::Closure(closure) => closure.return_type.clone().unwrap_or(Type::Void),
            Expr::Block(block) => {
                let mut last_type = Type::Void;
                for stmt in &block.stmts {
                    last_type = self.infer_node(stmt);
                }
                last_type
            }
            Expr::ArrayLiteral(elems) => {
                if let Some(first) = elems.first() {
                    let elem_type = self.infer_node(first);
                    Type::Array(Box::new(elem_type), Some(elems.len()))
                } else {
                    Type::Array(Box::new(Type::Void), None)
                }
            }
            Expr::Tuple(elems) => {
                let types: Vec<Type> = elems.iter().map(|e| self.infer_node(e)).collect();
                Type::Tuple(types)
            }
            Expr::StructLiteral(name, _) => Type::Named(name.clone()),
            Expr::EnumVariant(name, variant, _) => Type::Named(format!("{}::{}", name, variant)),
            Expr::Assignment(_, value) => self.infer_node(value),
            Expr::CompoundAssignment(_, _, _) => Type::Void,
            Expr::Ternary(cond, then, else_) => {
                let ct = self.infer_node(cond);
                if ct != Type::Bool {
                    self.add_error("Condition must be bool".to_string(), 0, 0);
                }
                let tt = self.infer_node(then);
                let et = self.infer_node(else_);
                let _ = self.env.unify(&tt, &et);
                tt
            }
            Expr::Range(_, _, _) => Type::Void,
            Expr::Slice(_, _, _) => Type::Slice(Box::new(Type::Void)),
            Expr::Spawn(_) => Type::Void,
            Expr::Await(_) => Type::Void,
            Expr::Try(_, _, _) => Type::Void,
            Expr::Throw(_) => Type::Never,
            Expr::Borrow(_, _) => Type::Reference(Box::new(Type::Void)),
            Expr::Move(expr) => self.infer_node(expr),
            _ => Type::Void,
        }
    }

    fn validate_node(&mut self, node: &ASTNode) -> Result<(), CompileError> {
        match node {
            ASTNode::Program(decls) => {
                for decl in decls {
                    self.validate_node(decl)?;
                }
            }
            ASTNode::Function(func) => {
                let prev_return = self.expected_return.clone();
                self.expected_return = func.return_type.clone();
                self.current_function = Some(func.name.clone());

                // Register function parameters in the environment
                for param in &func.params {
                    self.env
                        .types
                        .insert(param.name.clone(), param.param_type.clone());
                }

                if let Some(body) = &func.body {
                    self.validate_node(&ASTNode::Block(body.clone()))?;
                }

                // Remove parameters from environment after processing
                for param in &func.params {
                    self.env.types.remove(&param.name);
                }

                self.current_function = None;
                self.expected_return = prev_return;
            }
            ASTNode::Block(block) => {
                for stmt in &block.stmts {
                    self.validate_node(stmt)?;
                }
            }
            ASTNode::Let {
                name,
                value,
                var_type,
                is_mut: _,
            } => {
                let inferred = self.infer_node(value);

                if let Some(declared) = var_type {
                    if let Err(e) = self.env.unify(declared, &inferred) {
                        self.add_error(e, 0, 0);
                    }
                    self.env.types.insert(name.clone(), declared.clone());
                } else {
                    self.env.types.insert(name.clone(), inferred);
                }
            }
            // Handle const declarations - add to env.types
            ASTNode::Const(decl) => {
                self.env
                    .types
                    .insert(decl.name.clone(), decl.const_type.clone());
            }
            // Handle static declarations - add to env.types
            ASTNode::Static(decl) => {
                self.env
                    .types
                    .insert(decl.name.clone(), decl.var_type.clone());
            }
            ASTNode::If(if_stmt) => {
                let cond_type = self.infer_node(&if_stmt.condition);
                if cond_type != Type::Bool {
                    self.add_error("Condition must be bool".to_string(), 0, 0);
                }
                self.validate_node(&ASTNode::Block(if_stmt.then_block.clone()))?;
                if let Some(else_block) = &if_stmt.else_block {
                    self.validate_node(else_block)?;
                }
            }
            ASTNode::While(while_stmt) => {
                let cond_type = self.infer_node(&while_stmt.condition);
                if cond_type != Type::Bool {
                    self.add_error("Condition must be bool".to_string(), 0, 0);
                }
                let prev_loop = self.in_loop;
                self.in_loop = true;
                self.validate_node(&ASTNode::Block(while_stmt.body.clone()))?;
                self.in_loop = prev_loop;
            }
            ASTNode::Loop(loop_stmt) => {
                let prev_loop = self.in_loop;
                self.in_loop = true;
                self.validate_node(&ASTNode::Block(loop_stmt.body.clone()))?;
                self.in_loop = prev_loop;
            }
            ASTNode::For(for_stmt) => {
                self.validate_node(&for_stmt.iter)?;
                let prev_loop = self.in_loop;
                self.in_loop = true;
                self.validate_node(&ASTNode::Block(for_stmt.body.clone()))?;
                self.in_loop = prev_loop;
            }
            ASTNode::Match(match_stmt) => {
                // Type inference is now handled in infer_type
                let _ = self.infer_node(&match_stmt.expr);
                for arm in &match_stmt.arms {
                    self.validate_node(&arm.body)?;
                }
            }
            ASTNode::Return(expr) => {
                if let Some(e) = expr {
                    let expr_type = self.infer_node(e);
                    if let Some(expected) = &self.expected_return {
                        if let Err(e) = self.env.unify(expected, &expr_type) {
                            self.add_error(format!("Return type mismatch: {}", e), 0, 0);
                        }
                    }
                }
            }
            ASTNode::Break(_) => {
                if !self.in_loop {
                    self.add_error("Break outside of loop".to_string(), 0, 0);
                }
            }
            ASTNode::Throw(expr) => {
                let _ = self.infer_node(expr);
            }
            ASTNode::Attempt(attempt_stmt) => {
                self.validate_node(&ASTNode::Block(attempt_stmt.try_block.clone()))?;
                self.validate_node(&ASTNode::Block(attempt_stmt.recover_block.clone()))?;
            }
            ASTNode::Module(module) => {
                for item in &module.items {
                    self.validate_node(item)?;
                }
            }
            ASTNode::Entity(decl) => {
                for method in &decl.methods {
                    self.validate_node(&ASTNode::Function(method.clone()))?;
                }
            }
            ASTNode::Impl(decl) => {
                for method in &decl.methods {
                    self.validate_node(&ASTNode::Function(method.clone()))?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn infer_from_context(&mut self, expected: &Option<Type>, inferred: Type) -> Type {
        match expected {
            Some(exp) => {
                let _ = self.env.unify(exp, &inferred);
                exp.clone()
            }
            None => inferred,
        }
    }

    fn infer_complex_expression(&mut self, expr: &Expr, context: Option<Type>) -> Type {
        let inferred = self.infer_expr(expr);
        self.infer_from_context(&context, inferred)
    }

    fn infer_closure_type(&mut self, closure: &Closure) -> Type {
        let param_types: Vec<Type> = closure
            .params
            .iter()
            .map(|p| p.param_type.clone())
            .collect();

        let return_type = match &closure.return_type {
            Some(rt) => rt.clone(),
            None => self.infer_from_block(&closure.body),
        };

        Type::Function(Box::new(return_type), param_types)
    }

    fn infer_from_block(&mut self, block: &Block) -> Type {
        let mut last_type = Type::Void;
        for stmt in &block.stmts {
            last_type = self.infer_node(stmt);
        }
        last_type
    }

    fn infer_return_type(&mut self, body: &Option<Block>, declared_return: &Option<Type>) -> Type {
        let inferred_return = match body {
            Some(block) => {
                let block_type = self.infer_from_block(block);

                if let Some(last_stmt) = block.stmts.last() {
                    match last_stmt {
                        ASTNode::Return(expr) => match expr {
                            Some(e) => self.infer_node(e),
                            None => Type::Void,
                        },
                        _ => block_type,
                    }
                } else {
                    Type::Void
                }
            }
            None => Type::Void,
        };

        match declared_return {
            Some(declared) => {
                let _ = self.env.unify(declared, &inferred_return);
                declared.clone()
            }
            None => inferred_return,
        }
    }

    fn infer_match_arms(&mut self, arms: &[MatchArm]) -> Type {
        if arms.is_empty() {
            return Type::Void;
        }

        let arm_types: Vec<Type> = arms.iter().map(|arm| self.infer_match_arm(arm)).collect();

        if let Some(first) = arm_types.first() {
            for arm_type in arm_types.iter().skip(1) {
                let _ = self.env.unify(first, arm_type);
            }
            first.clone()
        } else {
            Type::Void
        }
    }

    fn infer_match_arm(&mut self, arm: &MatchArm) -> Type {
        self.infer_node(&arm.body)
    }

    fn infer_from_if_expr(&mut self, if_stmt: &IfStmt) -> Type {
        let then_type = self.infer_node(&ASTNode::Block(if_stmt.then_block.clone()));

        let else_type = match &if_stmt.else_block {
            Some(else_block) => self.infer_node(else_block),
            None => Type::Void,
        };

        let _ = self.env.unify(&then_type, &else_type);
        then_type
    }

    fn infer_loop_type(&mut self, loop_stmt: &LoopStmt) -> Type {
        self.infer_from_block(&loop_stmt.body)
    }

    fn infer_while_type(&mut self, while_stmt: &WhileStmt) -> Type {
        self.infer_from_block(&while_stmt.body)
    }

    fn infer_for_type(&mut self, for_stmt: &ForStmt) -> Type {
        self.infer_from_block(&for_stmt.body)
    }

    fn infer_try_type(&mut self, try_stmt: &AttemptStmt) -> Type {
        let try_type = self.infer_from_block(&try_stmt.try_block);
        let recover_type = self.infer_from_block(&try_stmt.recover_block);

        let _ = self.env.unify(&try_type, &recover_type);
        recover_type
    }

    fn resolve_type_vars(&mut self, t: &Type) -> Type {
        self.env.substitute(t)
    }

    fn unify_all(&mut self, types: &[Type]) -> Result<Type, String> {
        if types.is_empty() {
            return Ok(Type::Void);
        }

        let mut result = types[0].clone();
        for t in types.iter().skip(1) {
            self.env.unify(&result, t)?;
            result = self.env.substitute(&result);
        }

        Ok(result)
    }
}

pub fn check(ast: &ASTNode) -> Result<ASTNode, CompileError> {
    let mut checker = TypeChecker::new();
    checker.check(ast)
}
