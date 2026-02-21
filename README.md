# ASTRALANG

> Uma linguagem de programação compilada, de alta performance, projetada para competir com C, Rust e Go.

## Características Principais

- **Compilada (AOT):** Gera executáveis nativos através de LLVM
- **Tipagem Estática Forte:** Segurança de tipos em tempo de compilação
- **Inferência de Tipos:** O compilador deduce tipos automaticamente quando possível
- **Ownership Model:** Memória segura sem Garbage Collector obrigatório
- **GC Opcional:** Configure conforme sua necessidade
- **Concorrência Nativa:** Threads, async/await, channels e mutexes
- **OOP + Funcional:** Suporte completo a ambos paradigmas
- **Generics:** Código genérico com verificação em tempo de compilação
- **Sistema de Módulos:** Organização avançada de código

## Sintaxe

```astra
entity Saudacao {
    mensagem: str,
    
    fn new(mensagem: str) -> Self {
        Self { mensagem }
    }
    
    fn cumprimentar(&self) -> str {
        self.mensagem + ", Mundo!"
    }
}

fn main() {
    let saudacao = Saudacao::new("Olá");
    println(saudacao.cumprimentar());
}
```

## Instalação

```bash
# Clone o repositório
git clone https://github.com/astralang/astrac.git
cd astrac

# Compile o compilador
cargo build --release

# Adicione ao PATH
export PATH=$PATH:$(pwd)/target/release
```

## Uso

### Criar novo projeto

```bash
astrac new app meu_projeto
astrac new lib minha_biblioteca
```

### Compilar

```bash
astrac build
astrac build --release
astrac build --lib minha_lib
```

### Executar

```bash
astrac run
astrac run -- args
```

### Testar

```bash
astrac test
astrac test --coverage
```

### Formatar

```bash
astrac fmt
```

### Documentação

```bash
astrac doc
```

## Gerenciador de Pacotes (APM)

```bash
# Instalar pacote
apm install nome_pacote

# Publicar pacote
apm publish

# Atualizar pacotes
apm update
```

## Estrutura do Projeto

```
astralang/
├── compiler/           # Compilador
│   ├── lexer/         # Analisador léxico
│   ├── parser/        # Analisador sintático
│   ├── ast/           # Árvore sintática abstrata
│   ├── semantic_analysis/
│   ├── type_system/
│   ├── borrow_checker/
│   ├── optimizer/
│   ├── ir/
│   ├── codegen/
│   └── cli/
├── runtime/            # Runtime
│   ├── memory/
│   ├── gc/
│   ├── scheduler/
│   ├── ownership/
│   ├── concurrency/
│   └── error/
├── std/               # Biblioteca padrão
│   ├── io/
│   ├── math/
│   ├── collections/
│   ├── threading/
│   ├── net/
│   └── testing/
├── package-manager/   # Gerenciador de pacotes
├── examples/          # Exemplos
├── tests/            # Testes
├── benchmarks/        # Benchmarks
└── docs/             # Documentação
```

## Exemplos

Veja a pasta `examples/` para exemplos organizados por tópico:

- **fundamentals/** - Conceitos básicos
- **control_flow/** - Controle de fluxo
- **data_structures/** - Estruturas de dados
- **oop/** - Programação orientada a objetos
- **functional/** - Programação funcional
- **concurrency/** - Concorrência
- **design_patterns/** - Design Patterns
- **architecture/** - Arquitetura de software
- **advanced/** - Conceitos avançados

## Performance

AstraLang utiliza LLVM para geração de código, oferecendo performance competitiva com C e Rust.

## Contribuição

Contribuições são bem-vindas! Por favor, leia as diretrizes de contribuição antes de enviar PRs.

## Licença

MIT License

---

**AstraLang** - A linguagem do futuro, hoje.
