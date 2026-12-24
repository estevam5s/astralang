//! Módulo de Otimização
//!
//! Aplica otimizações no código intermediário

use crate::ast::*;

pub fn optimize(ast: &ASTNode) -> ASTNode {
    let mut optimized = constant_folding(ast);
    optimized = dead_code_elimination(&optimized);
    optimized
}

fn constant_folding(node: &ASTNode) -> ASTNode {
    match node {
        ASTNode::Expr(expr) => {
            let folded = fold_expression(expr);
            ASTNode::Expr(folded)
        }
        ASTNode::Block(block) => {
            let folded_stmts: Vec<ASTNode> = block.stmts.iter().map(constant_folding).collect();
            ASTNode::Block(Block {
                stmts: folded_stmts,
            })
        }
        ASTNode::If(if_stmt) => {
            let condition = constant_folding(&if_stmt.condition);
            let then_block = constant_folding(&ASTNode::Block(if_stmt.then_block.clone()));
            let else_block = if_stmt
                .else_block
                .as_ref()
                .map(|b| Box::new(constant_folding(b)));

            if let ASTNode::Expr(Expr::Literal(lit)) = &condition {
                if let Literal::Bool(true) = lit {
                    return then_block;
                } else if let Literal::Bool(false) = lit {
                    if let Some(else_b) = else_block {
                        return *else_b;
                    } else {
                        return ASTNode::Block(Block { stmts: vec![] });
                    }
                }
            }

            ASTNode::If(IfStmt {
                condition: Box::new(condition),
                then_block: if let ASTNode::Block(b) = then_block {
                    b
                } else {
                    if_stmt.then_block.clone()
                },
                else_block,
            })
        }
        ASTNode::While(while_stmt) => {
            let condition = constant_folding(&while_stmt.condition);
            let body = constant_folding(&ASTNode::Block(while_stmt.body.clone()));

            ASTNode::While(WhileStmt {
                condition: Box::new(condition),
                body: if let ASTNode::Block(b) = body {
                    b
                } else {
                    while_stmt.body.clone()
                },
                label: while_stmt.label.clone(),
            })
        }
        ASTNode::Loop(loop_stmt) => {
            let body = constant_folding(&ASTNode::Block(loop_stmt.body.clone()));

            ASTNode::Loop(LoopStmt {
                body: if let ASTNode::Block(b) = body {
                    b
                } else {
                    loop_stmt.body.clone()
                },
                label: loop_stmt.label.clone(),
            })
        }
        ASTNode::For(for_stmt) => {
            let iter = constant_folding(&for_stmt.iter);
            let body = constant_folding(&ASTNode::Block(for_stmt.body.clone()));

            ASTNode::For(ForStmt {
                var: for_stmt.var.clone(),
                iter: Box::new(iter),
                body: if let ASTNode::Block(b) = body {
                    b
                } else {
                    for_stmt.body.clone()
                },
                label: for_stmt.label.clone(),
            })
        }
        ASTNode::Match(match_stmt) => {
            let expr = constant_folding(&match_stmt.expr);
            let arms: Vec<MatchArm> = match_stmt
                .arms
                .iter()
                .map(|arm| {
                    let body = constant_folding(&arm.body);
                    let guard = arm.guard.as_ref().map(|g| Box::new(constant_folding(g)));
                    MatchArm {
                        pattern: arm.pattern.clone(),
                        guard,
                        body: Box::new(body),
                    }
                })
                .collect();

            ASTNode::Match(MatchStmt {
                expr: Box::new(expr),
                arms,
            })
        }
        ASTNode::Return(expr) => {
            if let Some(e) = expr {
                ASTNode::Return(Some(Box::new(constant_folding(e))))
            } else {
                node.clone()
            }
        }
        ASTNode::Program(decls) => {
            let folded_decls: Vec<ASTNode> = decls.iter().map(constant_folding).collect();
            ASTNode::Program(folded_decls)
        }
        _ => node.clone(),
    }
}

fn fold_expression(expr: &Expr) -> Expr {
    match expr {
        Expr::Binary(op, left, right) => {
            let folded_left = fold_node_as_expr(left);
            let folded_right = fold_node_as_expr(right);

            if let Expr::Literal(l_left) = &folded_left {
                if let Expr::Literal(l_right) = &folded_right {
                    if let Some(result) = evaluate_binary_op(op, l_left, l_right) {
                        return result;
                    }
                }
            }

            Expr::Binary(op.clone(), left.clone(), right.clone())
        }
        Expr::Unary(op, operand) => {
            let folded_operand = fold_node_as_expr(operand);

            if let Expr::Literal(lit) = &folded_operand {
                if let Some(result) = evaluate_unary_op(op, lit) {
                    return result;
                }
            }

            Expr::Unary(op.clone(), operand.clone())
        }
        Expr::Ternary(cond, then, else_) => {
            let folded_cond = fold_node_as_expr(cond);
            let folded_then = fold_node_as_expr(then);
            let folded_else = fold_node_as_expr(else_);

            if let Expr::Literal(Literal::Bool(true)) = &folded_cond {
                return folded_then;
            } else if let Expr::Literal(Literal::Bool(false)) = &folded_cond {
                return folded_else;
            }

            Expr::Ternary(cond.clone(), then.clone(), else_.clone())
        }
        _ => expr.clone(),
    }
}

fn fold_node_as_expr(node: &Box<ASTNode>) -> Expr {
    if let ASTNode::Expr(e) = node.as_ref() {
        fold_expression(e)
    } else {
        Expr::Literal(Literal::Int(0))
    }
}

fn evaluate_binary_op(op: &BinaryOp, left: &Literal, right: &Literal) -> Option<Expr> {
    match (op, left, right) {
        (BinaryOp::Add, Literal::Int(l), Literal::Int(r)) => {
            Some(Expr::Literal(Literal::Int(l + r)))
        }
        (BinaryOp::Sub, Literal::Int(l), Literal::Int(r)) => {
            Some(Expr::Literal(Literal::Int(l - r)))
        }
        (BinaryOp::Mul, Literal::Int(l), Literal::Int(r)) => {
            Some(Expr::Literal(Literal::Int(l * r)))
        }
        (BinaryOp::Div, Literal::Int(l), Literal::Int(r)) if *r != 0 => {
            Some(Expr::Literal(Literal::Int(l / r)))
        }
        (BinaryOp::Mod, Literal::Int(l), Literal::Int(r)) if *r != 0 => {
            Some(Expr::Literal(Literal::Int(l % r)))
        }

        (BinaryOp::Add, Literal::Float(l), Literal::Float(r)) => {
            Some(Expr::Literal(Literal::Float(l + r)))
        }
        (BinaryOp::Sub, Literal::Float(l), Literal::Float(r)) => {
            Some(Expr::Literal(Literal::Float(l - r)))
        }
        (BinaryOp::Mul, Literal::Float(l), Literal::Float(r)) => {
            Some(Expr::Literal(Literal::Float(l * r)))
        }
        (BinaryOp::Div, Literal::Float(l), Literal::Float(r)) if *r != 0.0 => {
            Some(Expr::Literal(Literal::Float(l / r)))
        }

        (BinaryOp::Equal, Literal::Int(l), Literal::Int(r)) => {
            Some(Expr::Literal(Literal::Bool(l == r)))
        }
        (BinaryOp::Equal, Literal::Float(l), Literal::Float(r)) => {
            Some(Expr::Literal(Literal::Bool(l == r)))
        }
        (BinaryOp::Equal, Literal::Bool(l), Literal::Bool(r)) => {
            Some(Expr::Literal(Literal::Bool(l == r)))
        }

        (BinaryOp::NotEqual, Literal::Int(l), Literal::Int(r)) => {
            Some(Expr::Literal(Literal::Bool(l != r)))
        }
        (BinaryOp::NotEqual, Literal::Float(l), Literal::Float(r)) => {
            Some(Expr::Literal(Literal::Bool(l != r)))
        }

        (BinaryOp::Less, Literal::Int(l), Literal::Int(r)) => {
            Some(Expr::Literal(Literal::Bool(l < r)))
        }
        (BinaryOp::Less, Literal::Float(l), Literal::Float(r)) => {
            Some(Expr::Literal(Literal::Bool(l < r)))
        }
        (BinaryOp::Greater, Literal::Int(l), Literal::Int(r)) => {
            Some(Expr::Literal(Literal::Bool(l > r)))
        }
        (BinaryOp::Greater, Literal::Float(l), Literal::Float(r)) => {
            Some(Expr::Literal(Literal::Bool(l > r)))
        }

        (BinaryOp::And, Literal::Bool(l), Literal::Bool(r)) => {
            Some(Expr::Literal(Literal::Bool(*l && *r)))
        }
        (BinaryOp::Or, Literal::Bool(l), Literal::Bool(r)) => {
            Some(Expr::Literal(Literal::Bool(*l || *r)))
        }

        _ => None,
    }
}

fn evaluate_unary_op(op: &UnaryOp, operand: &Literal) -> Option<Expr> {
    match (op, operand) {
        (UnaryOp::Neg, Literal::Int(n)) => Some(Expr::Literal(Literal::Int(-n))),
        (UnaryOp::Neg, Literal::Float(f)) => Some(Expr::Literal(Literal::Float(-f))),
        (UnaryOp::Not, Literal::Bool(b)) => Some(Expr::Literal(Literal::Bool(!b))),
        _ => None,
    }
}

fn dead_code_elimination(node: &ASTNode) -> ASTNode {
    match node {
        ASTNode::Block(block) => {
            let mut kept_stmts = Vec::new();
            let mut has_return = false;

            for stmt in &block.stmts {
                if has_return {
                    continue;
                }

                let stmt_eliminated = is_dead_stmt(stmt);

                if stmt_eliminated {
                    continue;
                }

                kept_stmts.push(dead_code_elimination(stmt));

                if is_terminator_stmt(stmt) {
                    has_return = true;
                }
            }

            ASTNode::Block(Block { stmts: kept_stmts })
        }
        ASTNode::If(if_stmt) => {
            let condition = dead_code_elimination(&if_stmt.condition);

            if let ASTNode::Expr(Expr::Literal(Literal::Bool(false))) = &condition {
                if let Some(else_block) = &if_stmt.else_block {
                    return dead_code_elimination(else_block);
                } else {
                    return ASTNode::Block(Block { stmts: vec![] });
                }
            }

            let then_block = dead_code_elimination(&ASTNode::Block(if_stmt.then_block.clone()));
            let else_block = if_stmt
                .else_block
                .as_ref()
                .map(|b| Box::new(dead_code_elimination(b)));

            ASTNode::If(IfStmt {
                condition: Box::new(condition),
                then_block: if let ASTNode::Block(b) = then_block {
                    b
                } else {
                    if_stmt.then_block.clone()
                },
                else_block,
            })
        }
        ASTNode::Program(decls) => {
            let kept_decls: Vec<ASTNode> = decls.iter().map(dead_code_elimination).collect();
            ASTNode::Program(kept_decls)
        }
        _ => node.clone(),
    }
}

fn is_dead_stmt(node: &ASTNode) -> bool {
    matches!(
        node,
        ASTNode::Expr(Expr::Literal(Literal::Int(0)))
            | ASTNode::Expr(Expr::Literal(Literal::Bool(false)))
    )
}

fn is_terminator_stmt(node: &ASTNode) -> bool {
    matches!(
        node,
        ASTNode::Return(_) | ASTNode::Break(_) | ASTNode::Throw(_)
    )
}

#[derive(Debug, Clone, Copy)]
pub enum OptLevel {
    O0,
    O1,
    O2,
    O3,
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
