# Nivel da linguagem

Com base na análise do código que examinei, o AstraLang parece ser uma linguagem de propósito geral de nível de sistema, com as seguintes características:

## Características observadas:

1. Linguagem compilada → Gera código LLVM IR
2. Tipagem estática → Tipos como i64, inferência de tipos
3. Influência principal: Rust → Sintaxe muito similar:
   - let e mut para variáveis
   - Funções com anotações de tipo (fn main() { })
   - Ownership/borrowing (existe um borrow_checker.rs)
4. Features modernas:
   - Traits e contratos
   - Enums e structs
   - Módulos
   - Closures
   - Pattern matching
   - Controle de fluxo (if-else, loops com break)
   - Entities (OOP)

## Nível técnico:
- Comparable a: Rust, Swift, Kotlin
- Paradigmas: Funcional + Orientada a objetos + Sistemas
- Uso pretendido: programação de sistemas, compiladores, ou linguagem de propósito geral

É um projeto interessante de linguagem de programação com aspirações de ser uma linguagem moderna, type-safe, compilada.