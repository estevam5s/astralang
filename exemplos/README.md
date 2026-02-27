# Guia de Uso - AstraLang

## Visão Geral

AstraLang é uma linguagem de programação compilada de alta performance, projetada para competir com C, Rust e Go.

## Como Compilar e Executar

### Pré-requisitos

- Rust (para compilar o compilador)
- LLVM (opcional, para gerar executáveis nativos)

### Compilando o Compilador

```bash
cd astralang/compiler
cargo build --release
```

### Executando um Arquivo .astra

```bash
# Usando o compilador recém-compilado
cd astralang/compiler
cargo run -- run ../examples/fundamentals/hello_simple.astra
```

Ou após compilar:

```bash
# Compilar o código-fonte para IR LLVM
./target/release/astrac build arquivo.astra

# Executar o arquivo .astra
./target/release/astrac run arquivo.astra
```

## Comandos do Compilador

| Comando | Descrição |
|---------|-----------|
| `astrac new <projeto>` | Criar novo projeto |
| `astrac build` | Compilar projeto |
| `astrac run` | Executar projeto |
| `astrac test` | Executar testes |
| `astrac fmt` | Formatar código |
| `astrac doc` | Gerar documentação |

## Opções de Build

```bash
# Release mode (otimizado)
astrac build --release

# Biblioteca
astrac build --lib

# Com otimização específica
astrac build -O2
```

## Sintaxe Básica

### Hello World

```astra
fn main() {
    println("Olá, Mundo!");
}
```

### Variáveis

```astra
// Imutável
let x = 5;

// Mutável
let mut y = 10;
y = 15;

// Com tipo explícito
let z: i32 = 20;
```

### Funções

```astra
fn soma(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let resultado = soma(5, 3);
    println("Resultado: {}", resultado);
}
```

### Estruturas de Controle

```astra
// If/Else
if x > 10 {
    println("Maior que 10");
} else {
    println("Menor ou igual a 10");
}

// While
let mut i = 0;
while i < 5 {
    println("{}", i);
    i = i + 1;
}

// Loop infinito
loop {
    if condicao {
        break;
    }
}
```

### Structs

```astra
struct Ponto {
    x: f64,
    y: f64,
}

fn main() {
    let p: Ponto = Ponto;
    p.x = 10.0;
    p.y = 20.0;
}
```

### Enums

```astra
enum Resultado {
    Ok,
    Erro,
}

enum Opcao<T> {
    Some(T),
    None,
}
```

### Entity (OOP)

```astra
entity Pessoa {
    nome: str,
    idade: i32,
    
    fn new(nome: str, idade: i32) -> Self {
        let p: Pessoa = Pessoa;
        p
    }
}
```

## Status dos Exemplos

### Exemplos Funcionando

| Arquivo | Status |
|---------|--------|
| fundamentals/hello_simple.astra | ✅ |
| fundamentals/hello_world.astra | ✅ |
| control_flow/simple_if.astra | ✅ |
| control_flow/simple_flow.astra | ✅ |
| control_flow/flow_control.astra | ✅ (simplificado) |

### Exemplos com Recursos Avançados

| Arquivo | Status | Observação |
|---------|--------|------------|
| data_structures/structs_enums.astra | ⚠️ | Enum com dados precisa de sintaxe simplificada |
| oop/entities.astra | ⚠️ | Construtores precisam de implementação |
| concurrency/concurrency.astra | ⚠️ | Recursos de concorrência em desenvolvimento |
| functional/functional.astra | ⚠️ | Funcional em desenvolvimento |
| architecture/architectures.astra | ⚠️ | Recursos avançados não suportados |
| design_patterns/*.astra | ⚠️ | Recursos avançados não suportados |

## Limitações Atuais

1. **Literais de struct**: Não suportados - use atribuição de campos
2. **Literais de array**: Não suportados
3. **Operadores compostos**: `+=`, `-=` etc. - use `a = a + b`
4. **Ranges em loops**: Não suportados - use while
5. **Enum com dados**: Sintaxe limitada
6. **Métodos integrados**: Alguns não disponíveis

## Instalando LLVM (Opcional)

Para gerar executáveis nativos:

```bash
# macOS
brew install llvm

# Ubuntu/Debian
sudo apt-get install llvm

# Fedora
sudo dnf install llvm
```

## Próximos Passos

- Implementar literais de struct
- Implementar literais de array
- Suportar operadores compostos
- Completar sistema de tipos
- Implementar semantic analysis completo
- Completar IR e code generation
- Adicionar runtime library

---

**AstraLang** - A linguagem do futuro, hoje.
