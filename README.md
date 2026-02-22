<p align="center">
  <img src="public/astralang.png" alt="AstraLang Logo" width="300"/>
</p>

<h1 align="center">AstraLang</h1>

<p align="center">
  <a href="#-sobre">Sobre</a> •
  <a href="#-características">Características</a> •
  <a href="#-instalação">Instalação</a> •
  <a href="#-uso-básico">Uso</a> •
  <a href="#-exemplos">Exemplos</a> •
  <a href="#-arquitetura">Arquitetura</a> •
  <a href="#-stack-tecnológico">Stack</a> •
  <a href="#-contribuição">Contribuição</a> •
  <a href="#-licença">Licença</a>
</p>

---

## 🌟 Sobre

AstraLang é uma **linguagem de programação compilada**, de alta performance, projetada para competir com as linguagens mais modernas do mercado como Rust, Go e C++. Desenvolvida com foco em **segurança, produtividade e performance**, AstraLang combina o melhor dos paradigmas orientado a objetos e funcional.

### Por que AstraLang?

- **Performance nativa**: Gera executáveis nativos através do LLVM, competitive com C e Rust
- **Memória segura**: Sistema de ownership que previne data races sem garbage collector obrigatório
- **Tipagem forte**: Segurança de tipos em tempo de compilação
- **Multi-paradigma**: Suporte completo a OOP e programação funcional
- **Concorrência nativa**: Threads, async/await, channels e mutexes
- **Desenvolvimento produtivo**: tooling moderno com LSP, formatter e debugger

---

## ✨ Características

### 🔧 Sistema de Tipos

| Feature | Descrição |
|---------|-----------|
| Tipos Primitivos | i8-i128, u8-u128, f32, f64, bool, char, str |
| Tipos Compostos | Arrays, Slices, Pointers, References, Tuples |
| Generics | Type parameters com trait bounds |
| Type Inference | Dedução automática de tipos |
| Enums | Tipos algébricos com variantes |

### 🏗️ Orientação a Objetos

| Feature | Descrição |
|---------|-----------|
| Entities | Classes com campos, métodos e construtores |
| Structs | Estruturas de dados simples |
| Herança | Suporte a herança de entidades |
| Traits/Contracts | Interfaces para polimorfismo |
| Encapsulamento | Modificadores de visibilidade |

### ⚡ Concorrência

| Feature | Descrição |
|---------|-----------|
| Async/Await | Sintaxe para programação assíncrona |
| Spawn | Criação de green threads |
| Channels | Comunicação entre threads |
| Mutex | Primitivas de sincronização |
| Atomics | Operações atômicas |

### 🛡️ Segurança de Memória

| Feature | Descrição |
|---------|-----------|
| Ownership | Sistema de propriedade sem GC |
| Borrowing | Referências imutáveis e mutáveis |
| Lifetimes | Anotações de tempo de vida |
| Move Semantics | Semântica de movimento para eficiência |

---

## 📦 Instalação

### Pré-requisitos

- **Rust** (1.70+)
- **LLVM** (14+)
- **Cargo** (vem com Rust)

### Compilação

```bash
# Clone o repositório
git clone https://github.com/astralang/astralang.git
cd astralang

# Compile o compilador
cd compiler
cargo build --release

# Adicione ao PATH
export PATH=$PATH:$(pwd)/target/release

# Volte ao diretório principal
cd ..
```

### Verificação

```bash
# Verifique a versão
astrac --version

# Execute o teste
echo 'fn main() { println("Olá, AstraLang!"); }' > hello.astra
astrac run hello.astra
```

---

## 🚀 Uso Básico

### Comandos Principais

```bash
# Criar novo projeto
astrac new app meu_projeto
astrac new lib minha_biblioteca

# Compilar projeto
astrac build
astrac build --release
astrac build --lib minha_lib

# Executar
astrac run
astrac run -- --arg1 valor1

# Testar
astrac test
astrac test --coverage

# Formatar código
astrac fmt

# Verificar tipos
astrac check

# Gerar documentação
astrac doc
```

### Servidor LSP

```bash
# Iniciar servidor de linguagem
astrac lsp

# Configure seu editor para conectar ao servidor
# Suporta: VSCode, Neovim, Emacs, Sublime Text
```

---

## 💻 Exemplos

### Hello World

```astra
fn main() {
    println("Olá, AstraLang!");
}
```

### Variáveis e Tipos

```astra
fn main() {
    // Imutável
    let x: i32 = 42;
    
    // Mutável
    let mut y: f64 = 3.14;
    y = 2.71;
    
    // Inferência de tipo
    let nome = "AstraLang";
    
    println("Valor: {}", x);
}
```

### Entities (Classes)

```astra
entity Pessoa {
    nome: str,
    idade: i32,
    
    fn new(nome: str, idade: i32) -> Self {
        Self { nome, idade }
    }
    
    fn cumprimentar(&self) -> str {
        "Olá, meu nome é " + self.nome
    }
}

fn main() {
    let pessoa = Pessoa::new("João", 30);
    println(pessoa.cumprimentar());
}
```

### Structs

```astra
struct Point {
    x: f64,
    y: f64,
}

fn distancia(p1: Point, p2: Point) -> f64 {
    let dx = p2.x - p1.x;
    let dy = p2.y - p1.y;
    (dx * dx + dy * dy).sqrt()
}

fn main() {
    let p1 = Point { x: 0.0, y: 0.0 };
    let p2 = Point { x: 3.0, y: 4.0 };
    println("Distância: {}", distancia(p1, p2));
}
```

### Enums

```astra
enum Resultado {
    Sucesso(i32),
    Erro(str),
    Processando,
}

fn dividir(a: i32, b: i32) -> Resultado {
    if b == 0 {
        Resultado::Erro("Divisão por zero!")
    } else {
        Resultado::Sucesso(a / b)
    }
}

fn main() {
    match dividir(10, 2) {
        Resultado::Sucesso(val) => println("Resultado: {}", val),
        Resultado::Erro(msg) => println("Erro: {}", msg),
        Resultado::Processando => println("Processando..."),
    }
}
```

### Generics

```astra
fn maior<T: Comparable>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn main() {
    println("Maior: {}", maior(5, 10));
    println("Maior: {}", maior(3.14, 2.71));
}
```

### Concorrência

```astra
fn tarefa(id: i32) {
    println("Tarefa {} iniciada", id);
}

fn main() {
    // Criar threads
    spawn tarefa(1);
    spawn tarefa(2);
    spawn tarefa(3);
    
    println("Todas as tarefas iniciadas!");
}
```

### Tratamento de Exceções

```astra
fn dividir_seguro(a: i32, b: i32) -> i32 {
    if b == 0 {
        throw "Divisão por zero!"
    }
    a / b
}

fn main() {
    attempt {
        let resultado = dividir_seguro(10, 0);
        println("Resultado: {}", resultado);
    } recover (e: str) {
        println("Erro capturado: {}", e);
    }
}
```

---

## 🏗️ Arquitetura

```
astralang/
├── compiler/                 # Compilador principal
│   └── src/
│       ├── lexer.rs         # Análise léxica
│       ├── parser.rs        # Análise sintática
│       ├── ast.rs           # Árvore sintática abstrata
│       ├── semantic_analysis.rs  # Análise semântica
│       ├── type_system.rs   # Sistema de tipos
│       ├── borrow_checker.rs    # Verificação de ownership
│       ├── optimizer.rs     # Otimizações
│       ├── ir.rs           # Intermediate Representation
│       ├── codegen.rs      # Geração de código LLVM
│       ├── lsp.rs          # Language Server Protocol
│       ├── formatter.rs    # Formatação de código
│       └── docgen.rs       # Geração de documentação
│
├── runtime/                  # Runtime da linguagem
│   ├── src/lib.rs          # Biblioteca runtime
│   └── astralc_runtime.c   # Runtime em C
│
├── std/                     # Biblioteca padrão
│   ├── io/                 # Entrada/saída
│   ├── math/               # Funções matemáticas
│   ├── collections/        # Estruturas de dados
│   ├── threading/          # Threading
│   └── testing/           # Utilitários de teste
│
├── package-manager/         # Gerenciador de pacotes (APM)
│
├── examples/               # Exemplos de código
│
├── tests/                 # Testes de integração
│
├── docs/                  # Documentação
│
├── benchmarks/            # Benchmarks de performance
│
└── public/               # Arquivos públicos
```

### Pipeline de Compilação

```
Código Fonte (.astra)
        │
        ▼
   ┌─────────┐
   │  Lexer  │  Tokenização
   └────┬────┘
        ▼
   ┌─────────┐
   │  Parser │  Análise sintática → AST
   └────┬────┘
        ▼
   ┌─────────────┐
   │  Semantic   │  Análise semântica
   │  Analysis   │
   └──────┬──────┘
        ▼
   ┌─────────────┐
   │   Type      │  Verificação de tipos
   │  Checker    │
   └──────┬──────┘
        ▼
   ┌─────────────┐
   │   Borrow    │  Ownership & Borrowing
   │  Checker    │
   └──────┬──────┘
        ▼
   ┌──────────┐
   │ Optimizer │  Otimizações
   └─────┬────┘
        ▼
   ┌───────┐
   │   IR   │  Intermediate Representation
   └──┬────┘
        ▼
   ┌────────────┐
   │  CodeGen   │  Geração → LLVM IR
   │  (LLVM)    │
   └─────┬──────┘
        ▼
   ┌──────────┐
   │  Linker  │  Linkedição
   └────┬─────┘
        ▼
   Executável Nativo
```

---

## 🛠️ Stack Tecnológico

### Linguagens e Frameworks

| Tecnologia | Uso |
|------------|-----|
| **Rust** | Implementação do compilador |
| **LLVM** | Geração de código nativo |
| **C** | Runtime de baixo nível |
| **Serde** | Serialização JSON (LSP) |

### Ferramentas

| Ferramenta | Descrição |
|------------|-----------|
| **Cargo** | Gerenciamento de build |
| **Clap** | CLI arguments |
| **Log** | Sistema de logging |

### Dependencies (Cargo.toml)

```toml
[dependencies]
log = "0.4"
env_logger = "0.10"
clap = { version = "4.0", features = ["derive"] }
thiserror = "1.0"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

---

## 📚 Documentação

| Documento | Descrição |
|-----------|-----------|
| [docs/ROADMAP.md](docs/ROADMAP.md) | Roadmap de desenvolvimento |
| [docs/ARQUITETURA.md](docs/ARQUITETURA.md) | Arquitetura interna |
| [docs/LANGUAGE_SPEC.md](docs/language_spec.md) | Especificação da linguagem |
| [docs/SERVIDOR_LSP.md](docs/servidor_lsp.md) | Guia do servidor LSP |
| [docs/INSTALACAO.md](docs/instalacao.md) | Guia de instalação |
| [RELEASE.md](RELEASE.md) | Histórico de versões |

---

## 🤝 Contribuição

Contribuições são bem-vindas! Para contribuir:

1. Fork o projeto
2. Crie uma branch (`git checkout -b feature/nova-feature`)
3. Commit suas mudanças (`git commit -m 'feat: nova feature'`)
4. Push para a branch (`git push origin feature/nova-feature`)
5. Abra um Pull Request

### Código de Conduta

- Seja respeitoso e inclusivo
- Mantenha o código limpo e documentado
- Siga as convenções do projeto
- Escreva testes para novas funcionalidades

---

## 📊 Performance

AstraLang utiliza LLVM para geração de código, oferecendo:

- **Performance competitiva** com C e Rust
- **Otimizações advanced** do LLVM (inlining, vectorization, etc)
- **Binary tiny** sem runtime overhead
- **Startup rápido** compilação AOT

Benchmarks comparativos serão adicionados em breve.

---

## 🔗 Links Úteis

- [Site Oficial](https://astralang.dev) *(em desenvolvimento)*
- [GitHub](https://github.com/astralang/astralang)
- [Discord](https://discord.gg/astralang) *(em desenvolvimento)*
- [Twitter](https://twitter.com/astralang) *(em desenvolvimento)*

---

## 📄 Licença

Este projeto está licenciado sob a **MIT License** - veja o arquivo [LICENSE](LICENSE) para detalhes.

---

<p align="center">
  Feito com ❤️ pela comunidade AstraLang<br>
  © 2024-2026 AstraLang Contributors
</p>
