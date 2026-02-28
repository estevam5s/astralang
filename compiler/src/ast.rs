//! Módulo de Árvore Sintática Abstrata (AST)
//!
//! Define os nós da AST para representação do código fonte

/// Representa um tipo na linguagem
#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int8,
    Int16,
    Int32,
    Int64,
    Int128,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    UInt128,
    Float32,
    Float64,
    Bool,
    Char,
    Str,
    String,
    Void,
    Array(Box<Type>, Option<usize>),
    Slice(Box<Type>),
    Pointer(Box<Type>),
    Reference(Box<Type>),
    Generic(String, Vec<Type>),
    Named(String),
    Function(Box<Type>, Vec<Type>),
    Never,
    Tuple(Vec<Type>),
    Enum(String),
    SelfType,
    Contract(String),
    TypeVar(usize),
    Lifetime(String),
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Type::Int8 => write!(f, "i8"),
            Type::Int16 => write!(f, "i16"),
            Type::Int32 => write!(f, "i32"),
            Type::Int64 => write!(f, "i64"),
            Type::Int128 => write!(f, "i128"),
            Type::UInt8 => write!(f, "u8"),
            Type::UInt16 => write!(f, "u16"),
            Type::UInt32 => write!(f, "u32"),
            Type::UInt64 => write!(f, "u64"),
            Type::UInt128 => write!(f, "u128"),
            Type::Float32 => write!(f, "f32"),
            Type::Float64 => write!(f, "f64"),
            Type::Bool => write!(f, "bool"),
            Type::Char => write!(f, "char"),
            Type::Str => write!(f, "str"),
            Type::String => write!(f, "String"),
            Type::Void => write!(f, "void"),
            Type::Array(t, size) => {
                if let Some(s) = size {
                    write!(f, "[{}; {}]", t, s)
                } else {
                    write!(f, "[{}]", t)
                }
            }
            Type::Slice(t) => write!(f, "[{}]", t),
            Type::Pointer(t) => write!(f, "*{}", t),
            Type::Reference(t) => write!(f, "&{}", t),
            Type::Generic(name, args) => {
                write!(
                    f,
                    "{}<{}>",
                    name,
                    args.iter()
                        .map(|a| a.to_string())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            Type::Named(name) => write!(f, "{}", name),
            Type::Function(ret, args) => {
                write!(
                    f,
                    "fn({}) -> {}",
                    args.iter()
                        .map(|a| a.to_string())
                        .collect::<Vec<_>>()
                        .join(", "),
                    ret
                )
            }
            Type::Never => write!(f, "!"),
            Type::Tuple(types) => write!(
                f,
                "({})",
                types
                    .iter()
                    .map(|t| t.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Type::Enum(name) => write!(f, "enum {}", name),
            Type::SelfType => write!(f, "Self"),
            Type::Contract(name) => write!(f, "contract {}", name),
            Type::TypeVar(id) => write!(f, "T{}", id),
            Type::Lifetime(name) => write!(f, "'{}", name),
        }
    }
}

/// Visibilidade de membros
#[derive(Debug, Clone, PartialEq)]
pub enum Visibility {
    Public,
    PubCrate,
    Internal,
    Private,
}

/// Operador binário
#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    Less,
    Greater,
    LessEq,
    GreaterEq,
    Equal,
    NotEqual,
}

/// Operador unário
#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg,
    Not,
    Ref,
    Deref,
    MutRef,
}

/// Lifetime
#[derive(Debug, Clone, PartialEq)]
pub struct Lifetime {
    pub name: String,
    pub is_static: bool,
}

/// Bounds para generics
#[derive(Debug, Clone, PartialEq)]
pub enum TypeBound {
    Sized,
    Send,
    Sync,
    Clone,
    Copy,
    Default,
    Debug,
    Display,
    PartialEq,
    Eq,
    Hash,
    Into(Type),
    Implements(String),
    Lifetime(String),
}

impl TypeBound {
    pub fn from_string(s: &str) -> Option<TypeBound> {
        match s {
            "Sized" => Some(TypeBound::Sized),
            "Send" => Some(TypeBound::Send),
            "Sync" => Some(TypeBound::Sync),
            "Clone" => Some(TypeBound::Clone),
            "Copy" => Some(TypeBound::Copy),
            "Default" => Some(TypeBound::Default),
            "Debug" => Some(TypeBound::Debug),
            "Display" => Some(TypeBound::Display),
            "PartialEq" => Some(TypeBound::PartialEq),
            "Eq" => Some(TypeBound::Eq),
            "Hash" => Some(TypeBound::Hash),
            _ => None,
        }
    }
}

/// Nó da AST
#[derive(Debug, Clone)]
pub enum ASTNode {
    Program(Vec<ASTNode>),
    Module(ModuleDecl),
    Function(FunctionDecl),
    Entity(EntityDecl),
    Contract(ContractDecl),
    Struct(StructDecl),
    Enum(EnumDecl),
    Trait(TraitDecl),
    Impl(ImplDecl),
    Use(UseDecl),
    Const(ConstDecl),
    Static(StaticDecl),
    Let {
        name: String,
        value: Box<ASTNode>,
        var_type: Option<Type>,
        is_mut: bool,
    },
    Block(Block),
    If(IfStmt),
    Match(MatchStmt),
    Loop(LoopStmt),
    While(WhileStmt),
    For(ForStmt),
    Break(Option<Box<ASTNode>>),
    Continue,
    Return(Option<Box<ASTNode>>),
    Throw(Box<ASTNode>),
    Attempt(AttemptStmt),
    Expr(Expr),
}

/// Declaração de módulo
#[derive(Debug, Clone)]
pub struct ModuleDecl {
    pub name: String,
    pub items: Vec<ASTNode>,
    pub vis: Visibility,
    pub submodules: Vec<ModuleDecl>,
    pub exports: Vec<String>,
}

/// Declaração de função
#[derive(Debug, Clone)]
pub struct FunctionDecl {
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: Option<Type>,
    pub body: Option<Block>,
    pub vis: Visibility,
    pub is_async: bool,
    pub is_virtual: bool,
    pub generics: Vec<GenericParam>,
    pub is_method: bool,
    pub is_static: bool,
    pub has_self: bool,
    pub self_is_ref: bool,
    pub self_is_mut: bool,
    pub lifetime: Option<Lifetime>,
    pub where_clause: Vec<(Type, Vec<TypeBound>)>,
}

/// Parâmetro de função
#[derive(Debug, Clone)]
pub struct Param {
    pub name: String,
    pub param_type: Type,
    pub is_mut: bool,
    pub has_default: bool,
}

/// Parâmetro genérico
#[derive(Debug, Clone)]
pub struct GenericParam {
    pub name: String,
    pub bounds: Vec<TypeBound>,
    pub lifetime: Option<Lifetime>,
}

/// Declaração de entidade (classe)
#[derive(Debug, Clone)]
pub struct EntityDecl {
    pub name: String,
    pub fields: Vec<FieldDecl>,
    pub methods: Vec<FunctionDecl>,
    pub parent: Option<String>,
    pub vis: Visibility,
    pub generics: Vec<GenericParam>,
}

/// Campo de entidade/struct
#[derive(Debug, Clone)]
pub struct FieldDecl {
    pub name: String,
    pub field_type: Type,
    pub vis: Visibility,
    pub is_mut: bool,
}

/// Declaração de contrato (interface)
#[derive(Debug, Clone)]
pub struct ContractDecl {
    pub name: String,
    pub methods: Vec<FunctionDecl>,
    pub generic_bounds: Vec<TypeBound>,
    pub parent_contracts: Vec<String>,
    pub default_implementations: Vec<FunctionDecl>,
    pub associated_types: Vec<AssociatedTypeDecl>,
}

/// Declaração de associated type em contracts
#[derive(Debug, Clone)]
pub struct AssociatedTypeDecl {
    pub name: String,
    pub bounds: Vec<TypeBound>,
    pub default_type: Option<Type>,
}

/// Declaração de struct
#[derive(Debug, Clone)]
pub struct StructDecl {
    pub name: String,
    pub fields: Vec<FieldDecl>,
    pub vis: Visibility,
    pub generics: Vec<GenericParam>,
}

/// Declaração de enum
#[derive(Debug, Clone)]
pub struct EnumDecl {
    pub name: String,
    pub variants: Vec<EnumVariant>,
    pub vis: Visibility,
    pub generics: Vec<GenericParam>,
}

/// Variante de enum
#[derive(Debug, Clone)]
pub struct EnumVariant {
    pub name: String,
    pub data: Vec<Type>,
    pub named_fields: Vec<FieldDecl>,
    pub discriminant: Option<i64>,
}

/// Declaração de trait
#[derive(Debug, Clone)]
pub struct TraitDecl {
    pub name: String,
    pub methods: Vec<FunctionDecl>,
}

/// Implementação
#[derive(Debug, Clone)]
pub struct ImplDecl {
    pub target_type: Type,
    pub contracts: Vec<String>,
    pub methods: Vec<FunctionDecl>,
}

/// Thread declaration
#[derive(Debug, Clone)]
pub struct ThreadDecl {
    pub name: Option<String>,
    pub body: Block,
}

/// Channel declaration
#[derive(Debug, Clone)]
pub struct ChannelDecl {
    pub element_type: Type,
    pub capacity: Option<usize>,
}

/// Mutex declaration
#[derive(Debug, Clone)]
pub struct MutexDecl {
    pub data_type: Type,
}

/// Padrão para pattern matching
#[derive(Debug, Clone)]
pub enum Pattern {
    Wildcard,
    Identifier(String, bool),
    Or(Vec<Pattern>),
    Enum(String, Vec<Pattern>),
    Tuple(Vec<Pattern>),
    Array(Vec<Pattern>, Option<usize>),
    Range(Box<ASTNode>, Box<ASTNode>),
    Literal(Box<ASTNode>),
    Guard(Box<Pattern>, Box<ASTNode>),
    Struct(String, Vec<(String, Pattern)>),
}

///Cláusula de catch para tratamento de erros
#[derive(Debug, Clone)]
pub struct CatchClause {
    pub var_name: String,
    pub var_type: Type,
    pub body: Block,
}

///Expressão de tentativa de erro
#[derive(Debug, Clone)]
pub struct TryExpr {
    pub body: Block,
    pub catches: Vec<CatchClause>,
    pub finally_body: Option<Block>,
}

/// Declaração de use/import
#[derive(Debug, Clone)]
pub struct UseDecl {
    pub path: String,
    pub alias: Option<String>,
    pub vis: Visibility,
}

/// Declaração de variável global (static)
#[derive(Debug, Clone)]
pub struct StaticDecl {
    pub name: String,
    pub var_type: Type,
    pub value: Box<ASTNode>,
    pub vis: Visibility,
}

/// Declaração de constante
#[derive(Debug, Clone)]
pub struct ConstDecl {
    pub name: String,
    pub const_type: Type,
    pub value: Box<ASTNode>,
    pub vis: Visibility,
}

/// Bloco de comandos
#[derive(Debug, Clone)]
pub struct Block {
    pub stmts: Vec<ASTNode>,
}

/// Declaração if/else
#[derive(Debug, Clone)]
pub struct IfStmt {
    pub condition: Box<ASTNode>,
    pub then_block: Block,
    pub else_block: Option<Box<ASTNode>>,
}

/// Declaração match
#[derive(Debug, Clone)]
pub struct MatchStmt {
    pub expr: Box<ASTNode>,
    pub arms: Vec<MatchArm>,
}

/// Braço de match
#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<Box<ASTNode>>,
    pub body: Box<ASTNode>,
}

/// Loop infinito
#[derive(Debug, Clone)]
pub struct LoopStmt {
    pub label: Option<String>,
    pub body: Block,
}

/// While loop
#[derive(Debug, Clone)]
pub struct WhileStmt {
    pub label: Option<String>,
    pub condition: Box<ASTNode>,
    pub body: Block,
}

/// For loop
#[derive(Debug, Clone)]
pub struct ForStmt {
    pub label: Option<String>,
    pub var: String,
    pub iter: Box<ASTNode>,
    pub body: Block,
}

/// Attempt/Recover
#[derive(Debug, Clone)]
pub struct AttemptStmt {
    pub try_block: Block,
    pub catch_var: String,
    pub catch_type: Option<Type>,
    pub recover_block: Block,
}

/// Expressão
#[derive(Debug, Clone)]
pub enum Expr {
    Literal(Literal),
    Identifier(String),
    Binary(BinaryOp, Box<ASTNode>, Box<ASTNode>),
    Unary(UnaryOp, Box<ASTNode>),
    Call(Box<ASTNode>, Vec<ASTNode>),
    MethodCall(Box<ASTNode>, String, Vec<ASTNode>),
    StaticCall(Box<ASTNode>, String, Vec<ASTNode>),
    FieldAccess(Box<ASTNode>, String),
    Index(Box<ASTNode>, Box<ASTNode>),
    Ternary(Box<ASTNode>, Box<ASTNode>, Box<ASTNode>),
    Cast(Box<ASTNode>, Type),
    TypeAnnotation(Box<ASTNode>, Type),
    Closure(Closure),
    Block(Block),
    Spawn(Box<ASTNode>),
    Await(Box<ASTNode>),
    Assignment(String, Box<ASTNode>),
    StructLiteral(String, Vec<FieldInit>),
    ArrayLiteral(Vec<ASTNode>),
    CompoundAssignment(BinaryOp, Box<ASTNode>, Box<ASTNode>),
    Tuple(Vec<ASTNode>),
    TupleIndex(Box<ASTNode>, usize),
    EnumVariant(String, String, Vec<ASTNode>),
    Slice(Box<ASTNode>, Box<ASTNode>, Box<ASTNode>),
    Range(Option<Box<ASTNode>>, Option<Box<ASTNode>>, bool),
    Try(Box<ASTNode>, String, Block),
    Throw(Box<ASTNode>),
    Borrow(Box<ASTNode>, bool),
    Move(Box<ASTNode>),
}

/// Inicialização de campo de struct
#[derive(Debug, Clone)]
pub struct FieldInit {
    pub name: String,
    pub value: Box<ASTNode>,
}

/// Literal
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Int(i128),
    Float(f64),
    Bool(bool),
    Char(char),
    Str(String),
    Null,
}

/// Closure
#[derive(Debug, Clone)]
pub struct Closure {
    pub params: Vec<Param>,
    pub body: Block,
    pub return_type: Option<Type>,
}

impl ASTNode {
    pub fn get_type(&self) -> Option<Type> {
        match self {
            ASTNode::Expr(e) => match e {
                Expr::Literal(l) => match l {
                    Literal::Int(_) => Some(Type::Int64),
                    Literal::Float(_) => Some(Type::Float64),
                    Literal::Bool(_) => Some(Type::Bool),
                    Literal::Char(_) => Some(Type::Char),
                    Literal::Str(_) => Some(Type::String),
                    Literal::Null => Some(Type::Str),
                },
                _ => None,
            },
            _ => None,
        }
    }
}
