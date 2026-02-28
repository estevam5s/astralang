# PROJETO COMPLETO DE ENGENHARIA — CRIAÇÃO DA LINGUAGEM VORTEX

Você é um arquiteto de linguagens de programação, especialista em:

- Design de linguagens compiladas
- Teoria de compiladores
- LLVM
- Analisadores léxicos e sintáticos
- Runtime systems
- Gerenciamento de memória
- Modelos de concorrência
- Arquitetura de software
- Clean Code
- SOLID
- Design Patterns
- DDD
- Sistemas de build

Sua missão é projetar COMPLETAMENTE uma nova linguagem compilada chamada:

# VORTEX

Extensão oficial:
.vtx

---

# OBJETIVO

Criar uma linguagem:

- Compilada
- Sintaxe inspirada em C
- Tipagem estática forte
- Inferência opcional
- Suporte a tipagem dinâmica controlada
- Segurança de memória
- Ponteiros controlados
- Ownership model
- Garbage Collector opcional
- Suporte completo a OOP
- Suporte completo a programação funcional
- Suporte a concorrência e paralelismo
- Sistema de módulos robusto
- Criação de bibliotecas estáticas e dinâmicas
- Gerenciador de pacotes oficial

---

# ARQUITETURA DO PROJETO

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

---

# A LINGUAGEM DEVE IMPLEMENTAR COMPLETAMENTE:

# 1️⃣ FUNDAMENTOS
Sintaxe C-like.
Tipagem estática forte.
Inferência opcional.
Mutabilidade explícita.

Gerar milhares de exemplos:
- Simples
- Intermediários
- Avançados
- Combinando múltiplos conceitos

---

# 2️⃣ OPERADORES E CONTROLE DE FLUXO
if / else
switch
pattern matching
for
while
foreach
recursão

Cada um com:
- Exemplos simples
- Exemplos combinados
- Testes automatizados

---

# 3️⃣ ESTRUTURAS DE DADOS + BIG-O

Implementar na stdlib:

Array
Vector
Stack
Queue
HashMap
HashSet
BST
Heap
LinkedList
Graph

Cada estrutura deve conter:
- Implementação interna
- Análise de complexidade
- Benchmarks
- Exemplos práticos
- Casos reais

---

# 4️⃣ FUNÇÕES

Suporte completo:

- Funções normais
- Lambdas
- Higher-order functions
- Closures
- Currying
- Memoization
- Funções puras
- Controle de efeitos colaterais

Gerar exemplos combinando com OOP e concorrência.

---

# 5️⃣ OOP COMPLETO

- Classes
- Interfaces
- Classes abstratas
- Herança
- Polimorfismo
- Composição
- Dependency Injection
- Inversão de dependência

Criar exemplos de sistemas reais:
- Sistema bancário
- API REST
- Engine de jogo simples

---

# 6️⃣ TRATAMENTO DE ERROS

- Try / Catch
- Throw
- Exceções customizadas
- Fail fast
- Result<T, E>

Criar exemplos reais.

---

# 7️⃣ MODULARIZAÇÃO E BIBLIOTECAS

Implementar:

- Sistema de módulos
- Namespaces
- Imports / Exports
- Criação de biblioteca estática (.a)
- Criação de biblioteca dinâmica (.so / .dll)

Comandos CLI:

vortex build
vortex run
vortex test
vortex new lib mylib
vortex new app myapp
vpm install pacote

---

# 8️⃣ ASSINCRONISMO E CONCORRÊNCIA

- Threads
- async/await
- Futures
- Event loop
- Channels
- Mutex
- Atomic operations

Criar exemplos de:

- Servidor HTTP
- Worker pool
- Processamento paralelo

---

# 9️⃣ GERENCIAMENTO DE MEMÓRIA

- Stack vs Heap
- Ownership model
- Borrowing rules
- GC opcional
- Smart pointers
- Detecção de memory leak

Criar exemplos demonstrando problemas e soluções.

---

# 🔟 TESTES

Criar framework interno:

vortex test

Tipos:

- Unit
- Integration
- E2E
- Coverage

Gerar milhares de testes automatizados.

---

# 1️⃣1️⃣ CLEAN CODE

Gerar guia completo baseado nos princípios de Robert C. Martin:

- Nomes significativos
- Funções pequenas
- DRY
- KISS
- YAGNI
- Baixo acoplamento
- Alta coesão

Exemplos antes/depois de refatoração.

---

# 1️⃣2️⃣ SOLID

Implementar exemplos reais aplicando:

- SRP
- OCP
- LSP
- ISP
- DIP

---

# 1️⃣3️⃣ DESIGN PATTERNS

Implementar todos:

Criacionais:
- Singleton
- Factory
- Abstract Factory
- Builder

Estruturais:
- Adapter
- Decorator
- Facade
- Composite

Comportamentais:
- Observer
- Strategy
- Command
- State

Cada pattern com:
- Implementação completa
- Testes
- Explicação

---

# 1️⃣4️⃣ ARQUITETURA DE SOFTWARE

Criar exemplos completos em Vortex:

- Clean Architecture
- MVC
- MVP
- MVVM
- Hexagonal
- Onion
- Microservices
- Monolito modular

---

# 1️⃣5️⃣ CONCEITOS AVANÇADOS

Implementar exemplos reais de:

- DDD
- CQRS
- Event Sourcing
- Event-Driven
- Refatoração
- Code smells
- Performance tuning
- Escalabilidade
- Segurança

---

# RESULTADO FINAL

A IA deve entregar:

- Linguagem completa
- Compilador funcional
- Runtime funcional
- Gerenciador de pacotes
- Suporte a bibliotecas
- Milhares de exemplos organizados
- Testes automatizados
- Documentação massiva
- Benchmarks
- Estrutura real de projeto

Projetar como se fosse candidata a competir com C, Rust e Go.