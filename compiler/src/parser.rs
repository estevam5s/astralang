//! Módulo de Análise Sintática (Parser)
//!
//! Converte tokens em Árvore Sintática Abstrata (AST)

use crate::ast::*;
use crate::lexer::{Token, TokenType};
use crate::CompileError;

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    generic_params: Vec<String>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            current: 0,
            generic_params: Vec::new(),
        }
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.current).unwrap()
    }

    fn check(&self, type_: TokenType) -> bool {
        self.peek().type_ == type_
    }

    fn check_any(&self, types: &[TokenType]) -> bool {
        types.iter().any(|t| self.check(t.clone()))
    }

    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn previous(&self) -> Token {
        self.tokens.get(self.current - 1).unwrap().clone()
    }

    fn is_at_end(&self) -> bool {
        self.peek().type_ == TokenType::Eof
    }

    fn consume(&mut self, type_: TokenType, message: &str) -> Result<Token, CompileError> {
        if self.check(type_) {
            Ok(self.advance())
        } else {
            Err(self.error(message))
        }
    }

    fn error(&self, message: &str) -> CompileError {
        let token = self.peek();
        CompileError {
            message: message.to_string(),
            line: token.line,
            column: token.column,
            filename: "".to_string(),
        }
    }

    fn synchronize(&mut self) {
        while !self.is_at_end() {
            if self.previous().type_ == TokenType::Semicolon {
                return;
            }
            if self.check(TokenType::KwFn) || self.check(TokenType::KwEntity) {
                return;
            }
            self.advance();
        }
    }

    fn match_any(&mut self, types: &[TokenType]) -> bool {
        if self.check_any(types) {
            self.current += 1;
            true
        } else {
            false
        }
    }

    pub fn parse(&mut self) -> Result<ASTNode, CompileError> {
        let mut declarations = Vec::new();

        while !self.is_at_end() {
            match self.declaration() {
                Ok(decl) => declarations.push(decl),
                Err(e) => {
                    if declarations.is_empty() {
                        if let Ok(stmt) = self.statement() {
                            declarations.push(stmt);
                            continue;
                        }
                    }
                    self.synchronize();
                    return Err(e);
                }
            }
        }

        Ok(ASTNode::Program(declarations))
    }

    fn skip_attributes(&mut self) {
        while self.check(TokenType::Hash) {
            // Skip #[attribute]
            self.advance(); // consume #
            if self.check(TokenType::LBracket) {
                self.advance(); // consume [
                                // Skip until ]
                while !self.check(TokenType::RBracket) && !self.is_at_end() {
                    self.advance();
                }
                if self.check(TokenType::RBracket) {
                    self.advance(); // consume ]
                }
            } else if self.check(TokenType::Identifier) {
                self.advance(); // consume attribute name
            }
        }
    }

    fn declaration(&mut self) -> Result<ASTNode, CompileError> {
        // Skip any attributes before the declaration
        self.skip_attributes();

        if self.check(TokenType::KwModule) {
            self.module_declaration()
        } else if self.check(TokenType::KwStatic) {
            self.static_declaration()
        } else if self.check(TokenType::KwFn) {
            self.function_declaration()
        } else if self.check(TokenType::KwEntity) {
            self.entity_declaration()
        } else if self.check(TokenType::KwContract) {
            self.contract_declaration()
        } else if self.check(TokenType::KwStruct) {
            self.struct_declaration()
        } else if self.check(TokenType::KwEnum) {
            self.enum_declaration()
        } else if self.check(TokenType::KwImpl) {
            self.impl_declaration()
        } else if self.check(TokenType::KwUse) {
            self.use_declaration()
        } else if self.check(TokenType::KwConst) {
            self.const_declaration()
        } else if self.check(TokenType::KwLet) {
            self.let_declaration()
        } else {
            self.statement()
        }
    }

    fn let_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let is_mut = if self.check(TokenType::KwMut) {
            self.advance();
            true
        } else {
            false
        };

        let name_token = self.consume(TokenType::Identifier, "Esperado nome da variável")?;

        let var_type = if self.check(TokenType::Colon) {
            self.advance();
            Some(self.type_()?)
        } else {
            None
        };

        self.consume(TokenType::Equal, "Esperado '=' após nome da variável")?;

        // Handle match expression specially
        if self.check(TokenType::KwMatch) {
            let match_node = self.match_expression()?;
            self.consume(TokenType::Semicolon, "Esperado ';' após expressão")?;
            return Ok(ASTNode::Let {
                name: name_token.lexeme,
                value: Box::new(match_node),
                var_type,
                is_mut,
            });
        }

        let value = self.expression()?;

        self.consume(TokenType::Semicolon, "Esperado ';' após expressão")?;

        Ok(ASTNode::Let {
            name: name_token.lexeme,
            value: Box::new(value),
            var_type,
            is_mut,
        })
    }

    fn module_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();
        let name_token = self.consume(TokenType::Identifier, "Esperado nome do módulo")?;
        self.consume(TokenType::LBrace, "Esperado '{' após nome do módulo")?;

        let mut items = Vec::new();
        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            items.push(self.declaration()?);
        }

        self.consume(TokenType::RBrace, "Esperado '}' no final do módulo")?;

        Ok(ASTNode::Module(ModuleDecl {
            name: name_token.lexeme,
            items,
            vis: Visibility::Internal,
            submodules: Vec::new(),
            exports: Vec::new(),
        }))
    }

    fn function_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let is_async = if self.check(TokenType::KwAsync) {
            self.advance();
            true
        } else {
            false
        };

        let name_token = self.consume(TokenType::Identifier, "Esperado nome da função")?;

        let mut generics = Vec::new();
        let mut generic_param_names = Vec::new();
        if self.check(TokenType::Less) {
            self.advance();
            loop {
                let param = self.consume(TokenType::Identifier, "Esperado parâmetro genérico")?;
                generic_param_names.push(param.lexeme.clone());

                let bounds = self.parse_trait_bounds()?;
                let lifetime = self.parse_lifetime_annotation()?;

                generics.push(GenericParam {
                    name: param.lexeme,
                    bounds,
                    lifetime,
                });
                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
            self.consume(TokenType::Greater, "Esperado '>' após genéricos")?;
        }

        self.generic_params = generic_param_names;

        self.consume(TokenType::LParen, "Esperado '(' após nome da função")?;
        let mut params = Vec::new();

        if !self.check(TokenType::RParen) {
            loop {
                params.push(self.parameter()?);
                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
        }
        self.consume(TokenType::RParen, "Esperado ')' após parâmetros")?;

        let return_type = if self.check(TokenType::Arrow) {
            self.advance();
            Some(self.type_()?)
        } else {
            None
        };

        self.generic_params = Vec::new();

        let has_self = params.iter().any(|p| p.name == "self");
        let self_is_ref = params
            .iter()
            .any(|p| matches!(p.param_type, Type::Reference(_)));
        let self_is_mut = params.iter().any(|p| p.is_mut);

        let body = if self.check(TokenType::LBrace) {
            Some(self.block()?)
        } else {
            None
        };

        Ok(ASTNode::Function(FunctionDecl {
            name: name_token.lexeme,
            params,
            return_type,
            body,
            vis: Visibility::Public,
            is_async,
            is_virtual: false,
            generics,
            is_method: has_self,
            is_static: false,
            has_self,
            self_is_ref,
            self_is_mut,
            lifetime: None,
            where_clause: Vec::new(),
        }))
    }

    fn parameter(&mut self) -> Result<Param, CompileError> {
        // Check for self parameter
        if self.check(TokenType::KwSelf) {
            self.advance();
            return Ok(Param {
                name: "self".to_string(),
                param_type: Type::SelfType,
                is_mut: false,
                has_default: false,
            });
        }

        // Check for &self or &mut self
        if self.check(TokenType::Ampersand) {
            self.advance();
            let is_mut = if self.check(TokenType::KwMut) {
                self.advance();
                true
            } else {
                false
            };

            if self.check(TokenType::KwSelf) {
                self.advance();
                return Ok(Param {
                    name: "self".to_string(),
                    param_type: if is_mut {
                        Type::Reference(Box::new(Type::SelfType))
                    } else {
                        Type::SelfType
                    },
                    is_mut,
                    has_default: false,
                });
            }

            // Not self, so it's a reference parameter - parse the type
            let inner = self.type_()?;
            return Ok(Param {
                name: "".to_string(), // Will be filled in caller
                param_type: Type::Reference(Box::new(inner)),
                is_mut,
                has_default: false,
            });
        }

        let is_mut = if self.check(TokenType::KwMut) {
            self.advance();
            true
        } else {
            false
        };

        let name_token = self.consume(TokenType::Identifier, "Esperado nome do parâmetro")?;

        // Handle optional type annotation
        let param_type = if self.check(TokenType::Colon) {
            self.advance();
            self.type_()?
        } else {
            Type::Named(name_token.lexeme.clone())
        };

        Ok(Param {
            name: name_token.lexeme,
            param_type,
            is_mut,
            has_default: false,
        })
    }

    fn type_(&mut self) -> Result<Type, CompileError> {
        if self.check(TokenType::Ampersand) {
            self.advance();
            let inner = self.type_()?;
            return Ok(Type::Reference(Box::new(inner)));
        }

        if self.check(TokenType::LBracket) {
            self.advance();
            let inner = self.type_()?;

            // Check for array with size: [T; n] or slice: [T]
            if self.check(TokenType::Semicolon) {
                // Array with size: [T; n]
                self.advance(); // consume ;
                let size = if self.check(TokenType::Integer) {
                    let size_token = self.advance();
                    size_token.lexeme.parse().ok()
                } else {
                    None
                };
                self.consume(TokenType::RBracket, "Esperado ']' após tamanho do array")?;
                return Ok(Type::Array(Box::new(inner), size));
            } else if self.check(TokenType::RBracket) {
                // Slice: [T]
                self.advance();
                return Ok(Type::Slice(Box::new(inner)));
            }

            // If neither, consume the bracket and return as slice
            self.consume(TokenType::RBracket, "Esperado ']' após tipo")?;
            return Ok(Type::Slice(Box::new(inner)));
        }

        // Check for tuple type: (T, U, ...)
        if self.check(TokenType::LParen) {
            self.advance();
            let mut types = Vec::new();

            // Handle empty tuple ()
            if self.check(TokenType::RParen) {
                self.advance();
                return Ok(Type::Tuple(types));
            }

            // Parse first type
            types.push(self.type_()?);

            // Parse additional types separated by comma
            while self.match_any(&[TokenType::Comma]) {
                types.push(self.type_()?);
            }

            self.consume(TokenType::RParen, "Esperado ')' após tipos da tupla")?;
            return Ok(Type::Tuple(types));
        }

        let base = self.base_type()?;

        if self.check(TokenType::Less) {
            self.advance();
            let mut args = Vec::new();
            loop {
                args.push(self.type_()?);
                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
            self.consume(TokenType::Greater, "Esperado '>' após tipos genéricos")?;
            return Ok(Type::Generic(base.to_string(), args));
        }

        Ok(base)
    }

    fn base_type(&mut self) -> Result<Type, CompileError> {
        let token = self.advance();

        let t = match token.lexeme.as_str() {
            "i8" => Type::Int8,
            "i16" => Type::Int16,
            "i32" => Type::Int32,
            "i64" => Type::Int64,
            "i128" => Type::Int128,
            "u8" => Type::UInt8,
            "u16" => Type::UInt16,
            "u32" => Type::UInt32,
            "u64" => Type::UInt64,
            "u128" => Type::UInt128,
            "f32" => Type::Float32,
            "f64" => Type::Float64,
            "bool" => Type::Bool,
            "char" => Type::Char,
            "str" => Type::Str,
            "String" => Type::String,
            "void" => Type::Void,
            "Self" | "self" => Type::SelfType,
            "contract" => {
                if self.check(TokenType::Identifier) {
                    let contract_name = self.advance().lexeme;
                    Type::Contract(contract_name)
                } else {
                    Type::Named(token.lexeme)
                }
            }
            _ => {
                if let Some(idx) = self.generic_params.iter().position(|p| p == &token.lexeme) {
                    Type::TypeVar(idx)
                } else {
                    Type::Named(token.lexeme)
                }
            }
        };

        Ok(t)
    }

    fn entity_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();
        let name_token = self.consume(TokenType::Identifier, "Esperado nome da entity")?;

        let mut generic_param_names = Vec::new();
        let mut generics = Vec::new();
        if self.check(TokenType::Less) {
            self.advance();
            loop {
                let param = self.consume(TokenType::Identifier, "Esperado parâmetro genérico")?;
                generic_param_names.push(param.lexeme.clone());
                let bounds = self.parse_trait_bounds()?;
                let lifetime = self.parse_lifetime_annotation()?;
                generics.push(GenericParam {
                    name: param.lexeme,
                    bounds,
                    lifetime,
                });
                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
            self.consume(TokenType::Greater, "Esperado '>' após genéricos")?;
        }

        self.generic_params = generic_param_names;

        let parent = if self.check(TokenType::KwInherits) {
            self.advance();
            Some(
                self.consume(TokenType::Identifier, "Esperado nome da classe pai")?
                    .lexeme,
            )
        } else {
            None
        };

        self.consume(TokenType::LBrace, "Esperado '{' após nome da entity")?;

        let mut fields = Vec::new();
        let mut methods = Vec::new();

        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            if self.check(TokenType::KwFn) {
                match self.function_declaration() {
                    Ok(ASTNode::Function(f)) => methods.push(f),
                    _ => {}
                }
            } else if self.check(TokenType::Identifier) {
                fields.push(self.field_declaration()?);
            } else {
                self.advance();
            }
        }

        self.consume(TokenType::RBrace, "Esperado '}' no final da entity")?;
        self.generic_params = Vec::new();

        Ok(ASTNode::Entity(EntityDecl {
            name: name_token.lexeme,
            fields,
            methods,
            parent,
            vis: Visibility::Public,
            generics,
        }))
    }

    fn field_declaration(&mut self) -> Result<FieldDecl, CompileError> {
        let is_mut = if self.check(TokenType::KwMut) {
            self.advance();
            true
        } else {
            false
        };

        let name_token = self.consume(TokenType::Identifier, "Esperado nome do campo")?;
        self.consume(TokenType::Colon, "Esperado ':' após nome do campo")?;
        let field_type = self.type_()?;

        if self.check(TokenType::Semicolon) {
            self.advance();
        } else if self.check(TokenType::Comma) {
            self.advance();
        }

        Ok(FieldDecl {
            name: name_token.lexeme,
            field_type,
            vis: Visibility::Public,
            is_mut,
        })
    }

    fn contract_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();
        let name_token = self.consume(TokenType::Identifier, "Esperado nome do contract")?;

        let mut generic_bounds = Vec::new();
        if self.check(TokenType::Less) {
            self.advance();
            loop {
                let bound_name = self.consume(TokenType::Identifier, "Esperado trait bound")?;
                let bound = TypeBound::from_string(&bound_name.lexeme)
                    .unwrap_or(TypeBound::Implements(bound_name.lexeme));
                generic_bounds.push(bound);
                if !self.match_any(&[TokenType::Comma, TokenType::Plus]) {
                    break;
                }
            }
            self.consume(TokenType::Greater, "Esperado '>' após generics")?;
        }

        // Parse trait inheritance: Contract extends Parent1 + Parent2
        let mut parent_contracts = Vec::new();
        if self.check(TokenType::KwInherits) || self.check(TokenType::Colon) {
            if self.check(TokenType::KwInherits) {
                self.advance();
            } else {
                self.advance(); // consume ':'
            }
            loop {
                let parent_name =
                    self.consume(TokenType::Identifier, "Esperado nome do contract pai")?;
                parent_contracts.push(parent_name.lexeme);
                if !self.match_any(&[TokenType::Plus, TokenType::Comma]) {
                    break;
                }
            }
        }

        self.consume(TokenType::LBrace, "Esperado '{' após nome do contract")?;

        let mut methods = Vec::new();
        let mut default_implementations = Vec::new();
        let mut associated_types = Vec::new();

        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            if self.check(TokenType::KwFn) {
                match self.interface_method_with_body() {
                    Ok((is_default, func)) => {
                        if is_default {
                            default_implementations.push(func);
                        } else {
                            methods.push(func);
                        }
                    }
                    _ => {}
                }
            } else if self.check(TokenType::KwType) {
                self.advance();
                let type_name =
                    self.consume(TokenType::Identifier, "Esperado nome do associated type")?;
                let mut bounds = Vec::new();
                let mut default_type = None;

                if self.check(TokenType::Colon) {
                    self.advance();
                    // Check for default type assignment: type Name: Type = Default
                    if self.check(TokenType::Identifier) {
                        let type_id = self.advance();
                        // Check if there's a default value
                        if self.check(TokenType::Equal) {
                            self.advance();
                            // Parse default type - simplified
                            default_type = Some(Type::Named(type_id.lexeme));
                        } else {
                            // It's a bound
                            let bound = TypeBound::from_string(&type_id.lexeme)
                                .unwrap_or(TypeBound::Implements(type_id.lexeme));
                            bounds.push(bound);
                            // Check for more bounds
                            while self.match_any(&[TokenType::Plus]) {
                                let bound_name =
                                    self.consume(TokenType::Identifier, "Esperado trait bound")?;
                                let bound = TypeBound::from_string(&bound_name.lexeme)
                                    .unwrap_or(TypeBound::Implements(bound_name.lexeme));
                                bounds.push(bound);
                            }
                        }
                    }
                }
                self.consume(TokenType::Semicolon, "Esperado ';' após associated type")?;
                associated_types.push(AssociatedTypeDecl {
                    name: type_name.lexeme,
                    bounds,
                    default_type,
                });
            }
        }

        self.consume(TokenType::RBrace, "Esperado '}' no final do contract")?;

        Ok(ASTNode::Contract(ContractDecl {
            name: name_token.lexeme,
            methods,
            generic_bounds,
            parent_contracts,
            default_implementations,
            associated_types,
        }))
    }

    fn interface_method_with_body(&mut self) -> Result<(bool, FunctionDecl), CompileError> {
        let _ = self.advance();
        let is_virtual = self.check(TokenType::KwVirtual);
        if is_virtual {
            self.advance();
        }

        let name_token = self.consume(TokenType::Identifier, "Esperado nome do método")?;

        self.consume(TokenType::LParen, "Esperado '(' após nome do método")?;
        let mut params = Vec::new();
        if !self.check(TokenType::RParen) {
            loop {
                let param_name =
                    self.consume(TokenType::Identifier, "Esperado nome do parâmetro")?;
                self.consume(TokenType::Colon, "Esperado ':' após nome do parâmetro")?;
                let param_type = self.type_()?;
                params.push(Param {
                    name: param_name.lexeme,
                    param_type,
                    is_mut: false,
                    has_default: false,
                });
                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
        }
        self.consume(TokenType::RParen, "Esperado ')' após parâmetros")?;

        let return_type = if self.check(TokenType::Arrow) {
            self.advance();
            Some(self.type_()?)
        } else {
            None
        };

        // Check if method has body (default implementation)
        let has_body = self.check(TokenType::LBrace);
        let body = if has_body { Some(self.block()?) } else { None };

        let is_default = has_body;

        Ok((
            is_default,
            FunctionDecl {
                name: name_token.lexeme,
                params,
                return_type,
                body,
                vis: Visibility::Public,
                is_async: false,
                is_virtual,
                generics: Vec::new(),
                is_method: false,
                is_static: false,
                has_self: false,
                self_is_ref: false,
                self_is_mut: false,
                lifetime: None,
                where_clause: Vec::new(),
            },
        ))
    }

    fn interface_method(&mut self) -> Result<FunctionDecl, CompileError> {
        let _ = self.advance();

        let name_token = self.consume(TokenType::Identifier, "Esperado nome do método")?;

        self.consume(TokenType::LParen, "Esperado '(' após nome do método")?;
        let mut params = Vec::new();
        if !self.check(TokenType::RParen) {
            loop {
                params.push(self.parameter()?);
                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
        }
        self.consume(TokenType::RParen, "Esperado ')' após parâmetros")?;

        let return_type = if self.check(TokenType::Arrow) {
            self.advance();
            Some(self.type_()?)
        } else {
            None
        };

        let has_self = params.iter().any(|p| p.name == "self");
        let self_is_ref = params
            .iter()
            .any(|p| matches!(p.param_type, Type::Reference(_)));
        let self_is_mut = params.iter().any(|p| p.is_mut);

        self.consume(
            TokenType::Semicolon,
            "Esperado ';' após assinatura do método",
        )?;

        Ok(FunctionDecl {
            name: name_token.lexeme,
            params,
            return_type,
            body: None,
            vis: Visibility::Public,
            is_async: false,
            is_virtual: false,
            generics: Vec::new(),
            is_method: has_self,
            is_static: false,
            has_self,
            self_is_ref,
            self_is_mut,
            lifetime: None,
            where_clause: Vec::new(),
        })
    }

    fn struct_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();
        let name_token = self.consume(TokenType::Identifier, "Esperado nome do struct")?;

        let mut generics = Vec::new();
        if self.check(TokenType::Less) {
            self.advance();
            loop {
                let param = self.consume(TokenType::Identifier, "Esperado parâmetro genérico")?;
                let bounds = self.parse_trait_bounds()?;
                let lifetime = self.parse_lifetime_annotation()?;
                generics.push(GenericParam {
                    name: param.lexeme,
                    bounds,
                    lifetime,
                });
                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
            self.consume(TokenType::Greater, "Esperado '>' após genéricos")?;
        }

        self.consume(TokenType::LBrace, "Esperado '{' após nome do struct")?;

        let mut fields = Vec::new();
        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            fields.push(self.field_declaration()?);
        }

        self.consume(TokenType::RBrace, "Esperado '}' no final do struct")?;

        Ok(ASTNode::Struct(StructDecl {
            name: name_token.lexeme,
            fields,
            vis: Visibility::Public,
            generics,
        }))
    }

    fn enum_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();
        let name_token = self.consume(TokenType::Identifier, "Esperado nome do enum")?;

        let mut generics = Vec::new();
        if self.check(TokenType::Less) {
            self.advance();
            loop {
                let param = self.consume(TokenType::Identifier, "Esperado parâmetro genérico")?;
                let bounds = self.parse_trait_bounds()?;
                let lifetime = self.parse_lifetime_annotation()?;
                generics.push(GenericParam {
                    name: param.lexeme,
                    bounds,
                    lifetime,
                });
                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
            self.consume(TokenType::Greater, "Esperado '>' após genéricos")?;
        }

        self.consume(TokenType::LBrace, "Esperado '{' após nome do enum")?;

        let mut variants = Vec::new();
        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            let var_name = self.consume(TokenType::Identifier, "Esperado nome da variante")?;

            let mut data = Vec::new();
            if self.check(TokenType::LParen) {
                self.advance();
                loop {
                    data.push(self.type_()?);
                    if !self.match_any(&[TokenType::Comma]) {
                        break;
                    }
                }
                self.consume(TokenType::RParen, "Esperado ')' após dados da variante")?;
            }

            self.consume(TokenType::Comma, "Esperado ',' após variante")?;

            variants.push(EnumVariant {
                name: var_name.lexeme,
                data,
                named_fields: Vec::new(),
                discriminant: None,
            });
        }

        self.consume(TokenType::RBrace, "Esperado '}' no final do enum")?;

        Ok(ASTNode::Enum(EnumDecl {
            name: name_token.lexeme,
            variants,
            vis: Visibility::Public,
            generics,
        }))
    }

    fn impl_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let target_type = self.type_()?;

        let mut contracts = Vec::new();
        if self.check(TokenType::KwFor) {
            self.advance();
            while !self.check(TokenType::LBrace) {
                contracts.push(
                    self.consume(TokenType::Identifier, "Esperado nome do contract")?
                        .lexeme,
                );
                self.match_any(&[TokenType::Comma, TokenType::Ampersand]);
            }
        }

        self.consume(TokenType::LBrace, "Esperado '{' após impl")?;

        let mut methods = Vec::new();
        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            if self.check(TokenType::KwFn) {
                let result = self.function_declaration();
                match result {
                    Ok(ASTNode::Function(f)) => {
                        methods.push(f);
                    }
                    _ => {}
                }
            } else {
                self.advance();
            }
        }

        self.consume(TokenType::RBrace, "Esperado '}' no final do impl")?;

        Ok(ASTNode::Impl(ImplDecl {
            target_type,
            contracts,
            methods,
        }))
    }

    #[allow(dead_code)]
    fn trait_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();
        let name_token = self.consume(TokenType::Identifier, "Esperado nome do trait")?;

        self.consume(TokenType::LBrace, "Esperado '{' após nome do trait")?;

        let mut methods = Vec::new();
        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            if self.check(TokenType::KwFn) {
                match self.interface_method() {
                    Ok(f) => methods.push(f),
                    _ => {}
                }
            }
        }

        self.consume(TokenType::RBrace, "Esperado '}' no final do trait")?;

        Ok(ASTNode::Trait(TraitDecl {
            name: name_token.lexeme,
            methods,
        }))
    }

    fn use_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let path_token = self.consume(TokenType::Identifier, "Esperado caminho do módulo")?;

        let alias = if self.check(TokenType::KwAs) {
            self.advance();
            Some(
                self.consume(TokenType::Identifier, "Esperado alias")?
                    .lexeme,
            )
        } else {
            None
        };

        self.consume(TokenType::Semicolon, "Esperado ';' após use")?;

        Ok(ASTNode::Use(UseDecl {
            path: path_token.lexeme,
            alias,
            vis: Visibility::Public,
        }))
    }

    fn static_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance(); // consume static

        let name_token = self.consume(TokenType::Identifier, "Esperado nome da variável global")?;

        self.consume(TokenType::Colon, "Esperado ':' após nome da variável")?;
        let var_type = self.type_()?;

        self.consume(TokenType::Equal, "Esperado '=' após tipo")?;
        let value = self.expression()?;

        self.consume(TokenType::Semicolon, "Esperado ';' após valor")?;

        Ok(ASTNode::Static(StaticDecl {
            name: name_token.lexeme,
            var_type,
            value: Box::new(value),
            vis: Visibility::Public,
        }))
    }

    fn const_declaration(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let name_token = self.consume(TokenType::Identifier, "Esperado nome da constante")?;

        self.consume(TokenType::Colon, "Esperado ':' após nome da constante")?;

        let const_type = self.type_()?;

        self.consume(TokenType::Equal, "Esperado '=' após tipo da constante")?;

        let value = self.expression()?;

        self.consume(TokenType::Semicolon, "Esperado ';' após valor da constante")?;

        Ok(ASTNode::Const(ConstDecl {
            name: name_token.lexeme,
            const_type,
            value: Box::new(value),
            vis: Visibility::Public,
        }))
    }

    fn statement(&mut self) -> Result<ASTNode, CompileError> {
        if self.check(TokenType::LBrace) {
            return self.block_statement();
        }

        if self.check(TokenType::KwIf) {
            return self.if_statement();
        }

        // Match pode ser usado como statement ou expressão
        if self.check(TokenType::KwMatch) {
            return self.match_statement();
        }

        if self.check(TokenType::KwLoop) {
            return self.loop_statement();
        }

        if self.check(TokenType::KwWhile) {
            return self.while_statement();
        }

        if self.check(TokenType::KwFor) {
            return self.for_statement();
        }

        if self.check(TokenType::KwReturn) {
            return self.return_statement();
        }

        if self.check(TokenType::KwBreak) {
            return self.break_statement();
        }

        if self.check(TokenType::KwContinue) {
            return self.continue_statement();
        }

        if self.check(TokenType::KwAttempt) {
            return self.attempt_statement();
        }

        if self.check(TokenType::KwThrow) {
            return self.throw_statement();
        }

        if self.check(TokenType::KwLet) {
            return self.let_declaration();
        }

        if self.check(TokenType::Identifier) {
            let name_token = self.peek().clone();
            let next_token = self.tokens.get(self.current + 1);
            if let Some(next) = next_token {
                // Simple assignment: x = value
                if next.type_ == TokenType::Equal {
                    self.advance();
                    self.advance();
                    let value = self.expression()?;
                    self.consume(TokenType::Semicolon, "Esperado ';'")?;
                    return Ok(ASTNode::Expr(Expr::Assignment(
                        name_token.lexeme,
                        Box::new(value),
                    )));
                }
                // Compound assignment: x += value, x -= value, etc.
                let compound_ops = [
                    TokenType::PlusEqual,
                    TokenType::MinusEqual,
                    TokenType::StarEqual,
                    TokenType::SlashEqual,
                    TokenType::PercentEqual,
                ];
                if compound_ops.contains(&next.type_) {
                    let op = self.advance().clone();
                    self.advance();
                    let value = self.expression()?;
                    self.consume(TokenType::Semicolon, "Esperado ';'")?;
                    let binop = match op.type_ {
                        TokenType::PlusEqual => BinaryOp::Add,
                        TokenType::MinusEqual => BinaryOp::Sub,
                        TokenType::StarEqual => BinaryOp::Mul,
                        TokenType::SlashEqual => BinaryOp::Div,
                        TokenType::PercentEqual => BinaryOp::Mod,
                        _ => BinaryOp::Add,
                    };
                    return Ok(ASTNode::Expr(Expr::CompoundAssignment(
                        binop,
                        Box::new(ASTNode::Expr(Expr::Identifier(name_token.lexeme))),
                        Box::new(value),
                    )));
                }
            }
        }

        let expr = self.expression()?;
        if self.check(TokenType::Semicolon) {
            self.advance();
        }
        Ok(expr)
    }

    fn block(&mut self) -> Result<Block, CompileError> {
        self.consume(TokenType::LBrace, "Esperado '{'")?;

        let mut stmts = Vec::new();
        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            if self.check(TokenType::RBrace) {
                break;
            }
            stmts.push(self.statement()?);
        }

        self.consume(TokenType::RBrace, "Esperado '}'")?;

        Ok(Block { stmts })
    }

    fn block_statement(&mut self) -> Result<ASTNode, CompileError> {
        Ok(ASTNode::Block(self.block()?))
    }

    fn if_statement(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let condition = self.expression()?;
        let then_block = self.block()?;

        let else_block = if self.check(TokenType::KwElse) {
            self.advance();
            if self.check(TokenType::KwIf) {
                Some(Box::new(self.if_statement()?))
            } else {
                Some(Box::new(ASTNode::Block(self.block()?)))
            }
        } else {
            None
        };

        Ok(ASTNode::If(IfStmt {
            condition: Box::new(condition),
            then_block,
            else_block,
        }))
    }

    fn match_statement(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        // Parse the expression being matched
        let expr = self.comparison()?;

        self.consume(TokenType::LBrace, "Esperado '{' após expressão do match")?;

        let mut arms = Vec::new();
        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            arms.push(self.match_arm()?);
        }

        self.consume(TokenType::RBrace, "Esperado '}' no final do match")?;

        Ok(ASTNode::Match(MatchStmt {
            expr: Box::new(expr),
            arms,
        }))
    }

    fn match_arm(&mut self) -> Result<MatchArm, CompileError> {
        let pattern = self.pattern()?;

        // Parse optional guard: pattern if condition => body
        let guard = if self.check(TokenType::KwIf) {
            self.advance();
            Some(Box::new(self.expression()?))
        } else {
            None
        };

        self.consume(TokenType::FatArrow, "Esperado '=>' após padrão")?;

        let body = self.expression()?;

        if self.check(TokenType::Comma) {
            self.advance();
        }

        Ok(MatchArm {
            pattern,
            guard,
            body: Box::new(body),
        })
    }

    fn pattern(&mut self) -> Result<Pattern, CompileError> {
        self.pattern_with_or()
    }

    fn pattern_with_or(&mut self) -> Result<Pattern, CompileError> {
        let mut patterns = Vec::new();
        patterns.push(self.pattern_single()?);

        while self.check(TokenType::Pipe) {
            self.advance();
            patterns.push(self.pattern_single()?);
        }

        if patterns.len() == 1 {
            Ok(patterns.remove(0))
        } else {
            Ok(Pattern::Or(patterns))
        }
    }

    fn pattern_single(&mut self) -> Result<Pattern, CompileError> {
        let token = self.advance();

        match token.type_ {
            TokenType::Identifier => {
                let name = token.lexeme.clone();
                if name == "_" {
                    return Ok(Pattern::Wildcard);
                }

                // Check for enum variant: VariantName(...)
                if self.check(TokenType::LParen) {
                    self.advance();
                    let mut fields = Vec::new();
                    while !self.check(TokenType::RParen) && !self.is_at_end() {
                        fields.push(self.pattern_single()?);
                        if !self.match_any(&[TokenType::Comma]) {
                            break;
                        }
                    }
                    self.consume(TokenType::RParen, "Esperado ')' após campos")?;
                    return Ok(Pattern::Enum(name, fields));
                }

                // Check for struct pattern: Type { field: pattern, ... }
                if self.check(TokenType::LBrace) {
                    self.advance();
                    let mut fields = Vec::new();
                    while !self.check(TokenType::RBrace) && !self.is_at_end() {
                        let field_name =
                            self.consume(TokenType::Identifier, "Esperado nome do campo")?;
                        self.consume(TokenType::Colon, "Esperado ':' após nome do campo")?;
                        let field_pattern = self.pattern_single()?;
                        fields.push((field_name.lexeme, field_pattern));
                        if !self.match_any(&[TokenType::Comma]) {
                            break;
                        }
                    }
                    self.consume(TokenType::RBrace, "Esperado '}' após campos")?;
                    return Ok(Pattern::Struct(name, fields));
                }

                // Check for enum with :: syntax
                if self.check(TokenType::ColonColon) {
                    self.advance();
                    let variant =
                        self.consume(TokenType::Identifier, "Esperado nome da variante")?;
                    let mut fields = Vec::new();
                    if self.check(TokenType::LParen) {
                        self.advance();
                        while !self.check(TokenType::RParen) && !self.is_at_end() {
                            fields.push(self.pattern_single()?);
                            if !self.match_any(&[TokenType::Comma]) {
                                break;
                            }
                        }
                        self.consume(TokenType::RParen, "Esperado ')' após campos")?;
                    }
                    return Ok(Pattern::Enum(
                        format!("{}::{}", name, variant.lexeme),
                        fields,
                    ));
                }

                Ok(Pattern::Identifier(name, false))
            }
            TokenType::LBracket => {
                // Array pattern: [a, b, c] or [first, .., last]
                let mut patterns = Vec::new();
                let mut has_rest = false;

                while !self.check(TokenType::RBracket) && !self.is_at_end() {
                    if self.check(TokenType::DotDot) {
                        self.advance();
                        has_rest = true;
                        break;
                    }
                    patterns.push(self.pattern_single()?);
                    if !self.match_any(&[TokenType::Comma]) {
                        break;
                    }
                }

                self.consume(TokenType::RBracket, "Esperado ']' após padrões")?;

                let size = if has_rest { None } else { Some(patterns.len()) };
                Ok(Pattern::Array(patterns, size))
            }
            TokenType::LParen => {
                // Tuple pattern: (a, b, c)
                let mut patterns = Vec::new();
                while !self.check(TokenType::RParen) && !self.is_at_end() {
                    patterns.push(self.pattern_single()?);
                    if !self.match_any(&[TokenType::Comma]) {
                        break;
                    }
                }
                self.consume(TokenType::RParen, "Esperado ')' após padrões")?;
                Ok(Pattern::Tuple(patterns))
            }
            TokenType::Integer => {
                let val: i128 = token.lexeme.parse().unwrap_or(0);
                let start = Box::new(ASTNode::Expr(Expr::Literal(Literal::Int(val))));

                if self.check(TokenType::DotDot) {
                    self.advance();
                    let inclusive = self.check(TokenType::Equal);
                    if inclusive {
                        self.advance();
                    }
                    if let TokenType::Integer = self.peek().type_ {
                        let end_token = self.advance();
                        let end_val: i128 = end_token.lexeme.parse().unwrap_or(0);
                        let end = Box::new(ASTNode::Expr(Expr::Literal(Literal::Int(end_val))));
                        return Ok(Pattern::Range(start, end));
                    }
                }
                Ok(Pattern::Literal(start))
            }
            TokenType::Float => {
                let val: f64 = token.lexeme.parse().unwrap_or(0.0);
                Ok(Pattern::Literal(Box::new(ASTNode::Expr(Expr::Literal(
                    Literal::Float(val),
                )))))
            }
            TokenType::StringLiteral => Ok(Pattern::Literal(Box::new(ASTNode::Expr(
                Expr::Literal(Literal::Str(token.lexeme)),
            )))),
            TokenType::KwTrue | TokenType::KwFalse => Ok(Pattern::Literal(Box::new(
                ASTNode::Expr(Expr::Literal(Literal::Bool(token.lexeme == "true"))),
            ))),
            _ => Ok(Pattern::Wildcard),
        }
    }

    fn loop_statement(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let label = if self.check(TokenType::Identifier) {
            let name = self.peek().lexeme.clone();
            let next_token = self.tokens.get(self.current + 1);
            if let Some(next) = next_token {
                if next.type_ == TokenType::Colon {
                    self.advance();
                    self.advance();
                    Some(name)
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        let body = self.block()?;

        Ok(ASTNode::Loop(LoopStmt { label, body }))
    }

    fn while_statement(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let label = if self.check(TokenType::Identifier) {
            let name = self.peek().lexeme.clone();
            let next_token = self.tokens.get(self.current + 1);
            if let Some(next) = next_token {
                if next.type_ == TokenType::Colon {
                    self.advance();
                    self.advance();
                    Some(name)
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        let condition = self.expression()?;
        let body = self.block()?;

        Ok(ASTNode::While(WhileStmt {
            label,
            condition: Box::new(condition),
            body,
        }))
    }

    fn for_statement(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let label = if self.check(TokenType::Identifier) {
            let name = self.peek().lexeme.clone();
            let next_token = self.tokens.get(self.current + 1);
            if let Some(next) = next_token {
                if next.type_ == TokenType::Colon {
                    self.advance();
                    self.advance();
                    Some(name)
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        let var = self.consume(TokenType::Identifier, "Esperado variável")?;

        self.consume(TokenType::KwIn, "Esperado 'in'")?;

        let iter = self.expression()?;
        let body = self.block()?;

        Ok(ASTNode::For(ForStmt {
            label,
            var: var.lexeme,
            iter: Box::new(iter),
            body,
        }))
    }

    fn return_statement(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let value = if self.check(TokenType::Semicolon) {
            None
        } else {
            Some(Box::new(self.expression()?))
        };

        self.consume(TokenType::Semicolon, "Esperado ';' após return")?;

        Ok(ASTNode::Return(value))
    }

    fn break_statement(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let value = if self.check(TokenType::Semicolon) {
            None
        } else {
            Some(Box::new(self.expression()?))
        };

        self.consume(TokenType::Semicolon, "Esperado ';' após break")?;

        Ok(ASTNode::Break(value))
    }

    fn continue_statement(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();
        self.consume(TokenType::Semicolon, "Esperado ';' após continue")?;

        Ok(ASTNode::Continue)
    }

    fn attempt_statement(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let try_block = self.block()?;

        self.consume(TokenType::KwRecover, "Esperado 'recover'")?;

        self.consume(TokenType::LParen, "Esperado '('")?;
        let catch_var = self.consume(TokenType::Identifier, "Esperado variável de erro")?;

        let catch_type = if self.check(TokenType::Colon) {
            self.advance();
            Some(self.type_()?)
        } else {
            None
        };

        self.consume(TokenType::RParen, "Esperado ')'")?;

        let recover_block = self.block()?;

        Ok(ASTNode::Attempt(AttemptStmt {
            try_block,
            catch_var: catch_var.lexeme,
            catch_type,
            recover_block,
        }))
    }

    fn throw_statement(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        let value = self.expression()?;

        self.consume(TokenType::Semicolon, "Esperado ';' após throw")?;

        Ok(ASTNode::Throw(Box::new(value)))
    }

    fn expression(&mut self) -> Result<ASTNode, CompileError> {
        if self.check(TokenType::KwMatch) {
            return self.match_expression();
        }
        self.ternary()
    }

    fn match_expression(&mut self) -> Result<ASTNode, CompileError> {
        let _ = self.advance();

        // Parse the expression being matched
        let expr = self.comparison()?;

        self.consume(TokenType::LBrace, "Esperado '{' após expressão do match")?;

        let mut arms = Vec::new();
        while !self.check(TokenType::RBrace) && !self.is_at_end() {
            arms.push(self.match_arm()?);
        }

        self.consume(TokenType::RBrace, "Esperado '}' no final do match")?;

        Ok(ASTNode::Match(MatchStmt {
            expr: Box::new(expr),
            arms,
        }))
    }

    fn ternary(&mut self) -> Result<ASTNode, CompileError> {
        if self.check(TokenType::KwMatch) {
            return self.match_expression();
        }

        let expr = self.or()?;

        if self.check(TokenType::Question) {
            self.advance();
            let then = Box::new(self.or()?);
            self.consume(TokenType::Colon, "Esperado ':' na expressão ternária")?;
            let else_ = Box::new(self.ternary()?);
            return Ok(ASTNode::Expr(Expr::Ternary(Box::new(expr), then, else_)));
        }

        Ok(expr)
    }

    fn or(&mut self) -> Result<ASTNode, CompileError> {
        if self.check(TokenType::KwMatch) {
            return self.match_expression();
        }

        let mut expr = self.and()?;

        while self.check(TokenType::OrOr) {
            let _ = self.advance();
            let right = Box::new(self.and()?);
            expr = ASTNode::Expr(Expr::Binary(BinaryOp::Or, Box::new(expr), right));
        }

        Ok(expr)
    }

    fn and(&mut self) -> Result<ASTNode, CompileError> {
        let mut expr = self.equality()?;

        while self.check(TokenType::AndAnd) {
            let _ = self.advance();
            let right = Box::new(self.equality()?);
            expr = ASTNode::Expr(Expr::Binary(BinaryOp::And, Box::new(expr), right));
        }

        Ok(expr)
    }

    fn equality(&mut self) -> Result<ASTNode, CompileError> {
        let mut expr = self.comparison()?;

        while self.check_any(&[TokenType::EqualEqual, TokenType::ExclamationEqual]) {
            let op_token = self.advance();
            let right = Box::new(self.comparison()?);
            let binop = if op_token.type_ == TokenType::EqualEqual {
                BinaryOp::Equal
            } else {
                BinaryOp::NotEqual
            };
            expr = ASTNode::Expr(Expr::Binary(binop, Box::new(expr), right));
        }

        Ok(expr)
    }

    fn comparison(&mut self) -> Result<ASTNode, CompileError> {
        let mut expr = self.addition()?;

        while self.check_any(&[
            TokenType::Less,
            TokenType::Greater,
            TokenType::LessEqual,
            TokenType::GreaterEqual,
        ]) {
            let op_token = self.advance();
            let right = Box::new(self.addition()?);
            let binop = match op_token.type_ {
                TokenType::Less => BinaryOp::Less,
                TokenType::Greater => BinaryOp::Greater,
                TokenType::LessEqual => BinaryOp::LessEq,
                TokenType::GreaterEqual => BinaryOp::GreaterEq,
                _ => BinaryOp::Equal,
            };
            expr = ASTNode::Expr(Expr::Binary(binop, Box::new(expr), right));
        }

        Ok(expr)
    }

    fn addition(&mut self) -> Result<ASTNode, CompileError> {
        let mut expr = self.multiplication()?;

        while self.check_any(&[TokenType::Plus, TokenType::Minus]) {
            let op_token = self.advance();
            let right = Box::new(self.multiplication()?);
            let binop = if op_token.type_ == TokenType::Plus {
                BinaryOp::Add
            } else {
                BinaryOp::Sub
            };
            expr = ASTNode::Expr(Expr::Binary(binop, Box::new(expr), right));
        }

        Ok(expr)
    }

    fn multiplication(&mut self) -> Result<ASTNode, CompileError> {
        let mut expr = self.unary()?;

        while self.check_any(&[TokenType::Star, TokenType::Slash, TokenType::Percent]) {
            let op_token = self.advance();
            let right = Box::new(self.unary()?);
            let binop = match op_token.type_ {
                TokenType::Star => BinaryOp::Mul,
                TokenType::Slash => BinaryOp::Div,
                _ => BinaryOp::Mod,
            };
            expr = ASTNode::Expr(Expr::Binary(binop, Box::new(expr), right));
        }

        Ok(expr)
    }

    fn unary(&mut self) -> Result<ASTNode, CompileError> {
        if self.check_any(&[
            TokenType::Exclamation,
            TokenType::Minus,
            TokenType::Ampersand,
        ]) {
            let op = self.advance();
            let right = Box::new(self.unary()?);
            let unary_op = match op.type_ {
                TokenType::Exclamation => UnaryOp::Not,
                TokenType::Minus => UnaryOp::Neg,
                TokenType::Ampersand => UnaryOp::Ref,
                _ => UnaryOp::Not,
            };
            return Ok(ASTNode::Expr(Expr::Unary(unary_op, right)));
        }

        self.call()
    }

    fn call(&mut self) -> Result<ASTNode, CompileError> {
        let mut expr = self.primary()?;

        loop {
            if self.check(TokenType::LParen) {
                self.advance();
                let mut args = Vec::new();

                if !self.check(TokenType::RParen) {
                    loop {
                        args.push(self.expression()?);
                        if !self.match_any(&[TokenType::Comma]) {
                            break;
                        }
                    }
                }

                self.consume(TokenType::RParen, "Esperado ')' após argumentos")?;
                expr = ASTNode::Expr(Expr::Call(Box::new(expr), args));
            } else if self.check(TokenType::Dot) {
                self.advance();

                // Check if it's a tuple index (number after dot)
                if self.check(TokenType::Integer) {
                    let t = self.advance();
                    let index: usize = t.lexeme.parse().unwrap_or(0);
                    expr = ASTNode::Expr(Expr::TupleIndex(Box::new(expr), index));
                } else {
                    let method =
                        self.consume(TokenType::Identifier, "Esperado nome do método ou índice")?;

                    if self.check(TokenType::LParen) {
                        self.advance();
                        let mut args = Vec::new();

                        if !self.check(TokenType::RParen) {
                            loop {
                                args.push(self.expression()?);
                                if !self.match_any(&[TokenType::Comma]) {
                                    break;
                                }
                            }
                        }

                        self.consume(TokenType::RParen, "Esperado ')' após argumentos")?;
                        expr = ASTNode::Expr(Expr::MethodCall(Box::new(expr), method.lexeme, args));
                    } else {
                        expr = ASTNode::Expr(Expr::FieldAccess(Box::new(expr), method.lexeme));
                    }
                }
            } else if self.check(TokenType::LBracket) {
                self.advance();

                // Check for slice range [start..end] or [start..=end]
                if self.check(TokenType::DotDot) || self.check(TokenType::DotDotEqual) {
                    let _inclusive = self.check(TokenType::DotDotEqual);
                    self.advance();

                    let end = if self.check(TokenType::RBracket) {
                        None
                    } else {
                        Some(self.expression()?)
                    };

                    self.consume(TokenType::RBracket, "Esperado ']' após range")?;

                    // For now, create a placeholder slice expression
                    expr = ASTNode::Expr(Expr::Slice(
                        Box::new(expr),
                        Box::new(ASTNode::Expr(Expr::Literal(Literal::Int(0)))),
                        end.map(Box::new)
                            .unwrap_or(Box::new(ASTNode::Expr(Expr::Literal(Literal::Int(0))))),
                    ));
                } else {
                    let index = self.expression()?;

                    // Check if this is a range (slice)
                    if self.check(TokenType::DotDot) || self.check(TokenType::DotDotEqual) {
                        self.advance();
                        let end = if self.check(TokenType::RBracket) {
                            None
                        } else {
                            Some(self.expression()?)
                        };
                        self.consume(TokenType::RBracket, "Esperado ']' após slice")?;

                        expr = ASTNode::Expr(Expr::Slice(
                            Box::new(expr),
                            Box::new(index),
                            end.map(Box::new)
                                .unwrap_or(Box::new(ASTNode::Expr(Expr::Literal(Literal::Int(0))))),
                        ));
                    } else {
                        self.consume(TokenType::RBracket, "Esperado ']' após índice")?;
                        expr = ASTNode::Expr(Expr::Index(Box::new(expr), Box::new(index)));
                    }
                }
            } else if self.check(TokenType::ColonColon) {
                // Enum variant: EnumName::VariantName(args) OR static method: TypeName::method(args)
                self.advance();
                let variant_name =
                    self.consume(TokenType::Identifier, "Esperado nome da variante")?;

                // Get enum name from the current expression
                let type_or_enum_name = match &expr {
                    ASTNode::Expr(Expr::Identifier(name)) => name.clone(),
                    _ => {
                        return Err(self.error("Esperado nome do tipo antes de ::"));
                    }
                };

                // Check if this looks like a static method call (capitalized first letter = type)
                // vs an enum variant (should be handled as enum variant)
                // For now, treat all :: calls as static method calls (Type::method())
                // This can be improved with semantic analysis to distinguish enum variants

                let mut args = Vec::new();
                if self.check(TokenType::LParen) {
                    self.advance();
                    while !self.check(TokenType::RParen) && !self.is_at_end() {
                        args.push(self.expression()?);
                        if !self.match_any(&[TokenType::Comma]) {
                            break;
                        }
                    }
                    self.consume(TokenType::RParen, "Esperado ')' após argumentos")?;
                }

                // If no parentheses, treat as static access (field or constant)
                if args.is_empty() {
                    expr = ASTNode::Expr(Expr::FieldAccess(
                        Box::new(ASTNode::Expr(Expr::Identifier(type_or_enum_name))),
                        variant_name.lexeme,
                    ));
                } else {
                    // Treat as static method call: TypeName::method(args)
                    expr = ASTNode::Expr(Expr::StaticCall(
                        Box::new(ASTNode::Expr(Expr::Identifier(type_or_enum_name))),
                        variant_name.lexeme,
                        args,
                    ));
                }
            } else {
                break;
            }
        }

        Ok(expr)
    }

    fn primary(&mut self) -> Result<ASTNode, CompileError> {
        // Match expression
        if self.check(TokenType::KwMatch) {
            return self.match_expression();
        }

        if self.check(TokenType::Integer) {
            let t = self.advance();
            let val: i128 = t.lexeme.parse().unwrap_or(0);
            return Ok(ASTNode::Expr(Expr::Literal(Literal::Int(val))));
        }

        if self.check(TokenType::Float) {
            let t = self.advance();
            let val: f64 = t.lexeme.parse().unwrap_or(0.0);
            return Ok(ASTNode::Expr(Expr::Literal(Literal::Float(val))));
        }

        if self.check(TokenType::StringLiteral) {
            let t = self.advance();
            let raw_str = t.lexeme;

            // Check for format string with {} placeholders
            if raw_str.contains("{}") {
                // Replace {} with %s for printf formatting (strings)
                let format_str = raw_str.replace("{}", "%s");
                return Ok(ASTNode::Expr(Expr::Literal(Literal::Str(format_str))));
            }

            return Ok(ASTNode::Expr(Expr::Literal(Literal::Str(raw_str))));
        }

        if self.check(TokenType::CharLiteral) {
            let t = self.advance();
            let c = t.lexeme.chars().next().unwrap_or('\0');
            return Ok(ASTNode::Expr(Expr::Literal(Literal::Char(c))));
        }

        if self.check(TokenType::KwTrue) {
            self.advance();
            return Ok(ASTNode::Expr(Expr::Literal(Literal::Bool(true))));
        }

        if self.check(TokenType::KwFalse) {
            self.advance();
            return Ok(ASTNode::Expr(Expr::Literal(Literal::Bool(false))));
        }

        if self.check(TokenType::KwNull) {
            self.advance();
            return Ok(ASTNode::Expr(Expr::Literal(Literal::Null)));
        }

        // Handle 'self' as identifier (for method calls)
        if self.check(TokenType::KwSelf) {
            let t = self.advance();
            return Ok(ASTNode::Expr(Expr::Identifier(t.lexeme.clone())));
        }

        if self.check(TokenType::Identifier) {
            let t = self.advance();
            let lexeme = t.lexeme.clone();

            // Verificar se é um tipo (keywords de tipos)
            // Also include Self for struct literals
            let is_type_keyword = lexeme == "str"
                || lexeme == "i8"
                || lexeme == "i16"
                || lexeme == "i32"
                || lexeme == "i64"
                || lexeme == "i128"
                || lexeme == "u8"
                || lexeme == "u16"
                || lexeme == "u32"
                || lexeme == "u64"
                || lexeme == "u128"
                || lexeme == "f32"
                || lexeme == "f64"
                || lexeme == "bool"
                || lexeme == "char"
                || lexeme == "void"
                || lexeme == "String"
                || lexeme == "Self";

            // Check for struct literal: Type { field: value, ... }
            // Only parse as struct literal if we see a valid field pattern (identifier followed by colon)
            // This prevents treating `if a { }` as a struct literal
            if self.check(TokenType::LBrace) && (is_type_keyword || lexeme == "Self") {
                // Look ahead to check if this is a valid struct literal pattern
                let mut lookahead_idx = self.current;
                let tokens = &self.tokens;

                // Advance past '{'
                if lookahead_idx < tokens.len() {
                    lookahead_idx += 1;
                }

                // Check if we have "identifier :" pattern (field) OR shorthand "identifier" pattern
                let is_struct_literal = if lookahead_idx < tokens.len() {
                    let next_token = &tokens[lookahead_idx];
                    next_token.type_ == TokenType::Identifier && {
                        // Look for colon after identifier OR just identifier followed by comma/brace
                        lookahead_idx + 1 < tokens.len()
                            && (tokens[lookahead_idx + 1].type_ == TokenType::Colon
                                || tokens[lookahead_idx + 1].type_ == TokenType::Comma
                                || tokens[lookahead_idx + 1].type_ == TokenType::RBrace)
                    }
                } else {
                    false
                };

                if is_struct_literal {
                    // This is a struct literal, parse it
                    self.advance(); // consume '{'
                    let mut fields = Vec::new();
                    while !self.check(TokenType::RBrace) && !self.is_at_end() {
                        let field_name_token =
                            self.consume(TokenType::Identifier, "Esperado nome do campo")?;

                        // Support shorthand: field instead of field: value
                        let field_name;
                        let value;
                        if self.check(TokenType::Colon) {
                            self.consume(TokenType::Colon, "Esperado ':' após nome do campo")?;
                            value = self.expression()?;
                            field_name = field_name_token.lexeme;
                        } else {
                            // Shorthand: field is equivalent to field: field
                            field_name = field_name_token.lexeme.clone();
                            value = ASTNode::Expr(Expr::Identifier(field_name_token.lexeme));
                        }

                        fields.push(FieldInit {
                            name: field_name,
                            value: Box::new(value),
                        });
                        if !self.match_any(&[TokenType::Comma]) {
                            break;
                        }
                    }
                    self.consume(TokenType::RBrace, "Esperado '}' após campos")?;
                    return Ok(ASTNode::Expr(Expr::StructLiteral(lexeme, fields)));
                }
            }

            return Ok(ASTNode::Expr(Expr::Identifier(lexeme)));
        }

        // Array literal: [value1, value2, ...]
        if self.check(TokenType::LBracket) {
            self.advance();
            let mut elements = Vec::new();
            while !self.check(TokenType::RBracket) && !self.is_at_end() {
                elements.push(self.expression()?);
                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
            self.consume(TokenType::RBracket, "Esperado ']' após elementos")?;
            return Ok(ASTNode::Expr(Expr::ArrayLiteral(elements)));
        }

        if self.check(TokenType::LParen) {
            self.advance();

            // Check if it's a tuple or single expression with parens
            if self.check(TokenType::RParen) {
                // Empty tuple
                self.consume(TokenType::RParen, "Esperado ')' após expressão")?;
                return Ok(ASTNode::Expr(Expr::Tuple(Vec::new())));
            }

            let first_expr = self.expression()?;

            if self.check(TokenType::Comma) {
                // It's a tuple!
                let mut elements = vec![first_expr];
                self.advance(); // consume comma

                while !self.check(TokenType::RParen) && !self.is_at_end() {
                    elements.push(self.expression()?);
                    if !self.match_any(&[TokenType::Comma]) {
                        break;
                    }
                }

                self.consume(TokenType::RParen, "Esperado ')' após elementos da tupla")?;
                return Ok(ASTNode::Expr(Expr::Tuple(elements)));
            } else {
                // Single expression in parentheses (type annotation)
                self.consume(TokenType::RParen, "Esperado ')' após expressão")?;
                return Ok(ASTNode::Expr(Expr::TypeAnnotation(
                    Box::new(first_expr),
                    Type::Void,
                )));
            }
        }

        if self.check(TokenType::Pipe) || self.check(TokenType::OrOr) {
            return self.closure();
        }

        Err(self.error("Expressão inválida"))
    }

    fn closure(&mut self) -> Result<ASTNode, CompileError> {
        // Handle both Pipe and OrOr (||) for closure syntax
        // If we see OrOr, it means we have || (two pipes for empty params)
        let mut param_count = 0;
        if self.check(TokenType::OrOr) {
            // Consume the OrOr and continue as if we had two pipes
            let _ = self.advance();
            param_count = 2; // We consumed || which represents two empty pipes
        } else {
            self.consume(TokenType::Pipe, "Esperado '|'")?;
            param_count = 1;
        }

        let mut params = Vec::new();
        if !self.check(TokenType::Pipe) && !self.check(TokenType::OrOr) && param_count < 2 {
            loop {
                let name = self.consume(TokenType::Identifier, "Esperado parâmetro")?;
                let param_type = if self.check(TokenType::Colon) {
                    self.advance();
                    Some(self.type_()?)
                } else {
                    None
                };
                params.push(Param {
                    name: name.lexeme,
                    param_type: param_type.unwrap_or(Type::Int32),
                    is_mut: false,
                    has_default: false,
                });
                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
        }

        // Handle both Pipe and OrOr for closing the parameter list
        if param_count < 2 {
            if self.check(TokenType::OrOr) {
                let _ = self.advance(); // Consume the second | of ||
            } else {
                self.consume(TokenType::Pipe, "Esperado '|'")?;
            }
        }

        // Optional return type annotation
        let return_type = if self.check(TokenType::Arrow) {
            self.advance();
            Some(self.type_()?)
        } else {
            None
        };

        // Support both block body { ... } and expression body
        let body = if self.check(TokenType::LBrace) {
            self.block()?
        } else {
            // Single expression body - create a block with one expression
            let expr = self.expression()?;
            Block { stmts: vec![expr] }
        };

        Ok(ASTNode::Expr(Expr::Closure(Closure {
            params,
            body,
            return_type,
        })))
    }
}

pub fn parse(tokens: Vec<Token>) -> Result<ASTNode, CompileError> {
    let mut parser = Parser::new(tokens);
    parser.parse()
}

impl Parser {
    fn parse_trait_bounds(&mut self) -> Result<Vec<TypeBound>, CompileError> {
        let mut bounds = Vec::new();

        if self.check(TokenType::Colon) {
            self.advance();
            loop {
                let bound_name = self.consume(TokenType::Identifier, "Esperado trait bound")?;
                let bound = TypeBound::from_string(&bound_name.lexeme)
                    .unwrap_or(TypeBound::Implements(bound_name.lexeme));
                bounds.push(bound);

                if !self.match_any(&[TokenType::Plus]) {
                    break;
                }
            }
        }

        Ok(bounds)
    }

    fn parse_lifetime_annotation(&mut self) -> Result<Option<Lifetime>, CompileError> {
        if self.check(TokenType::Colon) {
            self.advance();
            if self.check(TokenType::Identifier) && self.peek().lexeme.starts_with('\'') {
                let token = self.advance();
                let lifetime_name = token.lexeme.trim_start_matches('\'');
                let name = lifetime_name.to_string();
                let is_static = name == "static";
                return Ok(Some(Lifetime { name, is_static }));
            }
        }
        Ok(None)
    }

    fn parse_where_clause(&mut self) -> Result<Vec<(Type, Vec<TypeBound>)>, CompileError> {
        let mut where_clause = Vec::new();

        if self.check(TokenType::KwWhere) {
            self.advance();
            loop {
                let type_ = self.type_()?;
                self.consume(TokenType::Colon, "Esperado ':' em where clause")?;

                let mut bounds = Vec::new();
                loop {
                    let bound_name = self.consume(TokenType::Identifier, "Esperado trait bound")?;
                    let bound = TypeBound::from_string(&bound_name.lexeme)
                        .unwrap_or(TypeBound::Implements(bound_name.lexeme));
                    bounds.push(bound);

                    if !self.match_any(&[TokenType::Plus]) {
                        break;
                    }
                }

                where_clause.push((type_, bounds));

                if !self.match_any(&[TokenType::Comma]) {
                    break;
                }
            }
        }

        Ok(where_clause)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;

    #[test]
    fn test_parse_hello_world() {
        let tokens = tokenize("fn main() { println(\"Hello, World!\"); }").unwrap();
        let result = parse(tokens);
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_function() {
        let tokens = tokenize("fn add(a: i32, b: i32) -> i32 { a + b }").unwrap();
        let result = parse(tokens);
        assert!(result.is_ok());
    }
}
