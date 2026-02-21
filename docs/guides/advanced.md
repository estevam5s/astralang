# Conceitos Avançados

## Big-O e Complexidade

### O(1) - Constante
```astra
// Acesso a array por índice
let arr = [1, 2, 3];
let x = arr[0]; // O(1)

// Inserção no final de Vec
let mut v = Vec::new();
v.push(1); // O(1) amortizado
```

### O(log n) - Logarítmico
```astra
// Busca em árvore balanceada
fn busca_binaria(arr: &[i32], alvo: i32) -> Option<i32> {
    let mut left = 0;
    let mut right = arr.len() - 1;
    
    while left <= right {
        let mid = left + (right - left) / 2;
        if arr[mid] == alvo { return Some(mid as i32); }
        if arr[mid] < alvo { left = mid + 1; }
        else { right = mid - 1; }
    }
    None
}
```

### O(n) - Linear
```astra
// Busca em array
fn busca_linear(arr: &[i32], alvo: i32) -> Option<i32> {
    for (i, &item) in arr.iter().enumerate() {
        if item == alvo { return Some(i as i32); }
    }
    None
}

// Inserção no meio de Vec
let mut v = vec![1, 2, 3, 4, 5];
v.insert(2, 99); // O(n)
```

### O(n log n)
```astra
// Sorting
let mut v = vec![5, 2, 8, 1, 9];
v.sort(); // QuickSort/MergeSort - O(n log n)
```

### O(n²) - Quadrático
```astra
// Bubble sort
fn bubble_sort(arr: &mut Vec<i32>) {
    let n = arr.len();
    for i in 0..n {
        for j in 0..n-i-1 {
            if arr[j] > arr[j+1] {
                arr.swap(j, j+1);
            }
        }
    }
}
```

---

## Clean Code

### Nomes Significativos

```astra
// RUIM
let d;
// BOM
let dias_desde_criacao = 0;
let dias = 0;

// RUIM
fn calc(a: i32, b: i32) -> i32 { a + b }
// BOM
fn calcular_area_retangulo(largura: i32, altura: i32) -> i32 {
    largura * altura
}
```

### Funções Pequenas

```astra
// RUIM
fn processar_dados_e_salvar_e_enviar_email_e_gerar_relatorio() { ... }

// BOM
fn processar_dados() { ... }
fn salvar_dados() { ... }
fn enviar_email() { ... }
fn gerar_relatorio() { ... }
```

### DRY (Don't Repeat Yourself)

```astra
// RUIM
fn area_circulo(r: f64) -> f64 { 3.14 * r * r }
fn volume_cilindro(r: f64, a: f64) -> f64 { 3.14 * r * r * a }

// BOM
const PI = 3.14;
fn area_circulo(r: f64) -> f64 { PI * r * r }
fn volume_cilindro(r: f64, a: f64) -> f64 { area_circulo(r) * a }
```

---

## SOLID

### S - Single Responsibility

```astra
// RUIM - Múltiplas responsabilidades
entity Pedido {
    fn calcular_total(&self) { ... }
    fn enviar_email(&self) { ... }
    fn salvar_no_banco(&self) { ... }
}

// BOM - Responsabilidade única
entity Pedido { ... }
entity CalculadoraTotal { fn calcular(&self, pedido: &Pedido) { ... } }
entity EmailService { fn enviar(&self, pedido: &Pedido) { ... } }
entity PedidoRepository { fn salvar(&self, pedido: &Pedido) { ... } }
```

### O - Open/Closed

```astra
// Aberto para extensão, fechado para modificação
contract Desconto {
    fn calcular(pedido: &Pedido) -> f64;
}

entity DescontoClienteNovo implements Desconto {
    fn calcular(&self, pedido: &Pedido) -> f64 {
        pedido.total * 0.10
    }
}

entity DescontoVIP implements Desconto {
    fn calcular(&self, pedido: &Pedido) -> f64 {
        pedido.total * 0.20
    }
}
```

### L - Liskov Substitution

```astra
entity Passaro {
    fn voar(&self) { ... }
}

entity Pato inherits Passaro {
    fn voar(&self) { ... } // OK - Pato pode voar
}

entity Avestruz inherits Passaro {
    fn voar(&self) { 
        panic("Avestruz não voa!") 
        // VIOLA Liskov - não deveria herdar de Passaro
    }
}
```

### I - Interface Segregation

```astra
// RUIM - Interface gorda
contract Printer {
    fn print();
    fn scan();
    fn fax();
}

// BOM - Interfaces pequenas
contract Printable { fn print(); }
contract Scannable { fn scan(); }
contract Faxable { fn fax(); }
```

### D - Dependency Inversion

```astra
// RUIM - Depende de implementação concreta
entity PedidoService {
    repo: MySQLPedidoRepo,
    email: SendGridEmail,
}

// BOM - Depende de abstração
entity PedidoService {
    repo: PedidoRepository,
    email: EmailService,
}
```

---

## DDD - Domain Driven Design

### Entities vs Value Objects

```astra
// Entity - identidade própria
entity Usuario {
    id: str, // Identidade única
    nome: str,
    
    fn with_nome(mut self, nome: str) -> Self {
        self.nome = nome;
        self
    }
}

// Value Object - imutável, sem identidade
struct Endereco {
    rua: str,
    cidade: str,
    cep: str,
}

impl Endereco {
    fn new(rua: str, cidade: str, cep: str) -> Self {
        Self { rua, cidade, cep }
    }
    
    fn with_cep(mut self, cep: str) -> Self {
        // Retorna NOVO valor, não modifica
        Self { cep, ..self }
    }
}
```

### Aggregates

```astra
// Aggregate Root - ponto de entrada
entity CarrinhoAggregate {
    id: str,
    cliente_id: str,
    itens: Vec<Item>,
    
    fn adicionar_item(&mut self, item: Item) -> Result<(), DomainError> {
        // ÚNICO lugar que pode modificar itens
        self.itens.push(item);
        Ok(())
    }
}

// Item só pode ser acessado através do Aggregate
struct Item { produto_id: str, quantidade: i32 }
```
