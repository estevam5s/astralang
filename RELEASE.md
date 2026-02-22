# Releases - AstraLang

> Linguagem de programação compilada, de alta performance, com suporte a orientação a objetos, concorrência e sistema de tipos moderno.

---

## Versão 1.0.0 - "Production Ready"

*Data de lançamento: Fevereiro 2026*

### 🚀 Novas Funcionalidades

#### Compilador
- **Pipeline completo de compilação**: Lexer → Parser → Semantic Analysis → Type Check → Borrow Check → Optimization → IR → LLVM Codegen
- **Geração de código LLVM**: Suporte completo para LLVM IR com targeting para x86_64 e ARM64
- **Múltiplos níveis de otimização**: Suporte a -O0, -O1, -O2, -O3

#### Sistema de Tipos
- **Tipos primitivos completos**: i8, i16, i32, i64, i128, u8, u16, u32, u64, u128, f32, f64, bool, char, str, String
- **Tipos compostos**: Arrays, Slices, Pointers, References, Tuples, Enums
- **Generics**: Type parameters com bounds
- **Type Inference**: Inferência automática de tipos
- **Trait/Contract System**: Sistema de contratos para polimorfismo

#### Orientação a Objetos
- **Entities**: Classes com campos, métodos e construtores
- **Structs**: Estruturas de dados simples
- **Enums**: Tipos algébricos com variantes
- **Traits/Contracts**: Interfaces para polimorfismo
- **Herança**: Suporte a herança de entidades

#### Concorrência
- **Async/Await**: Sintaxe para programação assíncrona
- **Spawn**: Criação de threads/green threads
- **Channels**: Comunicação entre threads
- **Mutex/Atomic**: Primitivas de sincronização

#### Tratamento de Exceções
- **Throw/Recover**: Sistema de tratamento de exceções
- **Panic**: Tratamento de pânicos

#### Sistema de Módulos
- **Module System**: Organização de código em módulos
- **Use/Import**: Importação de módulos externos

### 🛠️ Melhorias

#### Lexer
- +80 tokens suportados
- Palavras-chave completas para OOP, concorrência e controle de fluxo
- Operadores aritméticos, lógicos e bitwise

#### Parser
- Parsing completo de todas as estruturas da linguagem
- Tratamento de erros de sintaxe com mensagens descritivas
- Suporte a comments (linha e bloco)

#### Semantic Analysis
- Resolução de nomes em escopos
- Validação de tipos
- Verificação de visibilidade

#### Borrow Checker (NOVO)
- Verificação de ownership
- Tracking de referências mutáveis/imutáveis
- Prevenção de data races em tempo de compilação

#### Otimizador (MELHORADO)
- Constant Folding
- Dead Code Elimination
- Copy Propagation
- Simplificação de expressões booleanas

#### LSP - Language Server Protocol (NOVO)
- Auto-completion com palavras-chave e tipos
- Go to Definition
- Find References
- Hover Information
- Diagnostic Reporting
- Suporte a múltiplos editores (VSCode, Neovim, Emacs, etc)

#### Biblioteca Padrão
- std.io: Operações de entrada/saída
- std.math: Funções matemáticas
- std.collections: Estruturas de dados
- std.threading: Suporte a threading

#### Ferramentas
- **Doc Generator**: Geração de documentação
- **Formatter**: Formatação de código
- **Package Manager**: Gerenciamento de dependências (em desenvolvimento)

### 🐛 Correções de Bugs
- Múltiplas correções no parser para expressões complexas
- Correções no type checker para generics
- Correções no borrow checker para referências
- Correções no code generator para tipos de ponto flutuante

---

## Versão 0.9.0 - "Feature Complete"

*Data de lançamento: Janeiro 2026*

### Novas Funcionalidades
- Sistema de tipos completo implementado
- Entidades (classes) com métodos
- Structs e Enums
- Match expressions
- Closures
- Módulos e imports

### Melhorias
- Parser melhorado para expressões complexas
- Semantic analysis expandida
- Type checker com inferência básica

---

## Versão 0.8.0 - "Concurrency"

*Data de lançamento: Janeiro 2026*

### Novas Funcionalidades
- Sintaxe async/await
- Spawn de threads
- Keywords: spawn, await, channel, mutex, atomic

### Melhorias
- Type system expandido com lifetimes
- Suporte a referências

---

## Versão 0.7.0 - "OOP Basics"

*Data de lançamento: Dezembro 2025*

### Novas Funcionalidades
- Entity (classes) com campos e métodos
- Struct definitions
- Enum definitions
- Trait/Contract system básico
- Herança básica

### Melhorias
- Parser para estruturas OOP
- Semantic analysis para OOP

---

## Versão 0.6.0 - "Type System"

*Data de lançamento: Dezembro 2025*

### Novas Funcionalidades
- Sistema completo de tipos
- Tipos genéricos básicos
- Type inference
- Trait bounds

### Melhorias
- Type checker reescrito
- Unificação de tipos

---

## Versão 0.5.0 - "Modules"

*Data de lançamento: Novembro 2025*

### Novas Funcionalidades
- Sistema de módulos
- Import/Use statements
- Visibility modifiers (pub, private, internal)

### Melhorias
- Parser para módulos
- Resolução de nomes

---

## Versão 0.4.0 - "Control Flow"

*Data de lançamento: Novembro 2025*

### Novas Funcionalidades
- If/else expressions
- Match expressions
- Loops: while, for, loop
- Break/continue com labels
- Return statements

### Melhorias
- Parser de controle de fluxo
- Semantic analysis para loops

---

## Versão 0.3.0 - "Functions"

*Data de lançamento: Outubro 2025*

### Novas Funcionalidades
- Function definitions
- Function calls
- Parameters e return types
- Closures

### Melhorias
- Parser de funções
- Type checking para funções

---

## Versão 0.2.0 - "Basics"

*Data de lançamento: Outubro 2025*

### Novas Funcionalidades
- Variáveis (let, mut)
- Tipos primitivos básicos
- Operadores aritméticos
- Operadores de comparação
- Operadores lógicos
- Comments

### Melhorias
- Lexer funcional
- Parser básico
- Code generation básico

---

## Versão 0.1.0 - "Alpha"

*Data de lançamento: Setembro 2025*

### Novas Funcionalidades
- Projeto inicial criado
- Estrutura básica do compilador
- Lexer com tokens básicos
- Parser AST simples
- Code generation LLVM básico

### Notas
- Primeira versão pública
- Funcionalidades limitadas
- Em desenvolvimento ativo

---

## Versão 0.0.5 - "Prototype"

*Data de lançamento: Agosto 2025*

### Novas Funcionalidades
- Protótipo do lexer
- Tokens básicos identificados
- Parser de expressões simples

---

## Versão 0.0.4 - "Tokenizer"

*Data de lançamento: Agosto 2025*

### Novas Funcionalidades
-Tokenizer funcional
- Recognizer de palavras-chave
- Recognizer de operadores

---

## Versão 0.0.3 - "Design"

*Data de lançamento: Julho 2025*

### Novas Funcionalidades
- Definição da sintaxe da linguagem
- Sistema de tipos preliminar
- Planejamento de features

---

## Versão 0.0.2 - "Planning"

*Data de lançamento: Julho 2025*

### Novas Funcionalidades
- Arquitetura do compilador definida
- Pipeline de compilação planejado
- Decisions de design

---

## Versão 0.0.1 - "Inception"

*Data de lançamento: Junho 2025*

### Novas Funcionalidades
- Repositório Git criado
- Estrutura de diretórios definida
- Cargo.toml configurado
- README inicial

---

## Próximas Versões Planejadas

### Versão 1.1.0
- Collections completas (Vec, HashMap, HashSet)
- Iterators
- Functional programming (map, filter, fold)
- Pattern matching avançado

### Versão 1.2.0
- Async runtime completo
- Network programming
- File system API
- Time/Date API

### Versão 1.3.0
- Macros
- Procedural macros
- Derive macros
- Attributes

### Versão 1.4.0
- Cargo integration completa
- crates.io publishing
- Versioning semântico

### Versão 2.0.0
- Estabilidade da API
- Performance otimizada
- Documentação completa
- Ecosystem maduro

---

*AstraLang - Uma linguagem de programação moderna, eficiente e expressiva.*
