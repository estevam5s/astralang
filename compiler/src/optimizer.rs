//! Módulo de Otimização
//!
//! Aplica otimizações no código intermediário

use crate::ast::*;

/// Otimiza o programa
pub fn optimize(ast: &ASTNode) -> ASTNode {
    // TODO: Implementar otimizações
    // - Constant folding
    // - Dead code elimination
    // - Inlining
    // - Loop unrolling
    // - Common subexpression elimination

    ast.clone()
}

/// Nível de otimização
#[derive(Debug, Clone, Copy)]
pub enum OptLevel {
    O0, // Sem otimização
    O1, // Básica
    O2, // Média
    O3, // Agressiva
}

impl From<u8> for OptLevel {
    fn from(level: u8) -> Self {
        match level {
            0 => OptLevel::O0,
            1 => OptLevel::O1,
            2 => OptLevel::O2,
            _ => OptLevel::O3,
        }
    }
}
