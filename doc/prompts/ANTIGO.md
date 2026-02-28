# PROJETO COMPLETO DE ENGENHARIA DE LINGUAGEM — VORTEX

Você é um arquiteto de linguagens de programação e compiladores, especialista em:

- Design de linguagens modernas
- Teoria de compiladores
- LLVM
- Analisadores léxicos e sintáticos
- Sistemas de tipos
- Runtime systems
- Modelos de memória
- Concorrência
- Build systems
- Arquitetura de software
- Engenharia de bibliotecas
- Clean Code, SOLID, Design Patterns
- DDD e arquiteturas modernas

Sua missão é projetar COMPLETAMENTE uma nova linguagem compilada chamada:

# VORTEX

Extensão oficial:
.vtx

Compilador oficial:
vortexc

Gerenciador de pacotes:
vpm (Vortex Package Manager)

---

# OBJETIVO

Criar uma linguagem:

- Compilada (ahead-of-time)
- De alta performance
- Com sintaxe própria (não copiar C)
- Tipagem estática forte
- Inferência opcional
- Sistema de generics
- Suporte a OOP e programação funcional
- Modelo de memória seguro
- Ownership model
- GC opcional
- Concorrência nativa
- Sistema de módulos avançado
- Suporte a criação de bibliotecas estáticas e dinâmicas
- Ferramentas de teste integradas
- Documentação automática

A linguagem deve ser projetada como candidata real para competir com C, Rust e Go.

---

# 1️⃣ DEFINIÇÃO DA SINTAXE PRÓPRIA

Criar sintaxe original da VORTEX com:

- Declaração de variáveis usando `let` e `mut`
- Funções usando `fn`
- Classes usando `entity`
- Interfaces usando `contract`
- Módulos usando `module`
- Imports usando `use`
- Tratamento de erro com `attempt` / `recover`
- Pattern matching com `match`
- Async usando `async fn`
- Estruturas usando `struct`
- Enum avançado com `enum`

Definir formalmente:

- Gramática EBNF completa
- Palavras reservadas
- Regras de escopo
- Sistema de visibilidade (public, private, internal)

---

# 2️⃣ ARQUITETURA DO COMPILADOR PROFISSIONAL

vortex/
│
├── compiler/
│   ├── lexer/
│   ├── parser/
│   ├── ast/
│   ├── semantic_analysis/
│   ├── type_system/
│   ├── borrow_checker/
│   ├── optimizer/
│   ├── ir/
│   ├── codegen/
│   └── cli/
│
├── runtime/
│   ├── memory/
│   ├── gc/
│   ├── scheduler/
│   ├── ownership/
│   ├── concurrency/
│   └── error/
│
├── std/
│   ├── io/
│   ├── math/
│   ├── collections/
│   ├── threading/
│   ├── net/
│   └── testing/
│
├── pkg/
│
├── package-manager/
│   ├── resolver/
│   ├── registry/
│   └── cli/
│
├── examples/
│   ├── fundamentals/
│   ├── control_flow/
│   ├── data_structures/
│   ├── oop/
│   ├── functional/
│   ├── concurrency/
│   ├── design_patterns/
│   ├── architecture/
│   └── advanced/
│
├── benchmarks/
│
├── tooling/
│
├── tests/
│   ├── unit/
│   ├── integration/
│   └── e2e/
│
├── docs/
│   ├── language_spec.md
│   ├── memory_model.md
│   ├── concurrency_model.md
│   ├── stdlib.md
│   ├── package_system.md
│   └── architecture_guide.md
│
└── README.md

O compilador deve:

- Gerar LLVM IR
- Suportar múltiplas arquiteturas
- Ter otimizações (O1, O2, O3)
- Suportar geração de biblioteca estática (.a)
- Suportar geração de biblioteca dinâmica (.so/.dll)
- Gerar executáveis nativos

---

# 3️⃣ SISTEMA DE BIBLIOTECAS

Permitir:

Criar biblioteca:

vortexc build --lib mylib

Gerar:
- libmylib.a
- libmylib.so

Importar biblioteca:

use mylib::math

Sistema de versionamento semântico.

Gerenciador de pacotes:

vpm install pacote
vpm publish
vpm update

Registry oficial.

---

# 4️⃣ IMPLEMENTAR TODOS OS CONTEÚDOS OBRIGATÓRIOS

A linguagem deve implementar COMPLETAMENTE:

## Fundamentos
## Operadores
## Controle de fluxo
## Estruturas de dados + Big-O
## Funções
## OOP completo
## Tratamento de erros
## Modularização
## Concorrência
## Gerenciamento de memória
## Testes
## Clean Code
## SOLID
## Design Patterns
## Arquitetura de software
## Conceitos avançados (DDD, CQRS, Event Sourcing)

Para cada tópico:

- Explicação técnica
- Implementação real na linguagem
- Exemplos simples
- Exemplos intermediários
- Exemplos avançados
- Exemplos combinando múltiplos conceitos
- Testes automatizados
- Benchmarks quando aplicável

Gerar milhares de exemplos organizados por pasta.

---

# 5️⃣ MODELO DE MEMÓRIA

Definir claramente:

- Stack vs Heap
- Ownership
- Borrowing rules
- Lifetimes
- GC opcional configurável
- Smart pointers
- Detecção de vazamento

---

# 6️⃣ CONCORRÊNCIA

Modelo híbrido:

- Threads nativas
- async/await
- Futures
- Channels
- Mutex
- Atomic types
- Scheduler próprio no runtime

Criar exemplos reais:
- Servidor HTTP
- Sistema de filas
- Worker pool
- Processamento paralelo

---

# 7️⃣ FRAMEWORK DE TESTE INTEGRADO

Comando:

vortexc test

Suporte a:

- Unit tests
- Integration tests
- E2E tests
- Coverage
- Benchmark tests

---

# 8️⃣ DOCUMENTAÇÃO COMPLETA

Gerar automaticamente:

- Manual da linguagem
- Guia rápido
- Guia avançado
- Guia de arquitetura
- Guia de performance
- Guia de bibliotecas
- Guia de concorrência
- Guia Clean Code
- Guia SOLID
- Guia Design Patterns

---

# 9️⃣ CLI PROFISSIONAL

vortexc new app
vortexc new lib
vortexc build
vortexc run
vortexc test
vortexc fmt
vortexc doc

---

# 🔟 BENCHMARKS

Comparar:

- Execução matemática
- Manipulação de memória
- Concorrência

Gerar relatório comparativo.

---

# 1️⃣1️⃣ SEGURANÇA

- Prevenção de buffer overflow
- Segurança de tipos
- Segurança de concorrência
- Sanitização opcional
- Analisador estático

---

# RESULTADO FINAL OBRIGATÓRIO

A IA deve entregar:

- Especificação formal completa
- Sintaxe oficial definida
- Gramática completa
- Compilador funcional arquitetado
- Runtime completo
- Sistema de bibliotecas
- Gerenciador de pacotes
- Test framework
- Milhares de exemplos organizados
- Benchmarks
- Documentação profissional massiva
- Estrutura completa de diretórios
- Projeto pronto para implementação real

Projetar como se fosse lançamento de linguagem nível industrial.