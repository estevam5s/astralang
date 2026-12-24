# 3️⃣ Estruturas de Dados + Big-O

## 📌 Introdução à Notação Big-O

Big-O descreve a complexidade de um algoritmo:

| Notação | Nome | Exemplo |
|---------|------|---------|
| O(1) | Constante | Acesso a array por índice |
| O(log n) | Logarítmico | Busca binária |
| O(n) | Linear | Loop simples |
| O(n log n) | Linearítmico | Merge sort |
| O(n²) | Quadrático | Loop aninhado |
| O(2^n) | Exponencial | Fibonacci recursivo |
| O(n!) | Fatorial | Permutações |

---

## 📌 Arrays

### Array Fixo

```astra
fn main() {
    // Array fixo com tipo e tamanho
    let numeros: [i32; 5] = [1, 2, 3, 4, 5];
    
    // Acesso por índice - O(1)
    println("Primeiro: {}", numeros[0]);
    println("Último: {}", numeros[4]);
    
    // Tamanho
    println("Tamanho: {}", numeros.len());
    
    // Iterar - O(n)
    for num in numeros {
        println("Valor: {}", num);
    }
}
```

### Operações Big-O

| Operação | Complexidade |
|----------|--------------|
| Acesso | O(1) |
| Inserção no final | O(1) amortizado |
| Inserção no meio | O(n) |
| Remoção | O(n) |
| Busca | O(n) |

---

## 📌 Tuplas

```astra
fn main() {
    // Tupla com tipos diferentes
    let pessoa = ("João", 30, 1.75);
    
    // Acesso por índice
    println("Nome: {}", pessoa.0);
    println("Idade: {}", pessoa.1);
    println("Altura: {}", pessoa.2);
    
    // Desempacotamento
    let (nome, idade, altura) = pessoa;
    println("{} tem {} anos e {}m", nome, idade, altura);
    
    // Tupla nomeada com struct
    struct Coordenada {
        x: f64,
        y: f64,
    }
    
    let ponto = Coordenada { x: 10.0, y: 20.0 };
    println("Ponto: ({}, {})", ponto.x, ponto.y);
}
```

---

## 📌 Structs (Estruturas)

```astra
struct Pessoa {
    nome: str,
    idade: i32,
    email: str,
}

struct Produto {
    nome: str,
    preco: f64,
    quantidade: i32,
}

fn main() {
    let pessoa = Pessoa {
        nome: "Maria",
        idade: 28,
        email: "maria@email.com",
    };
    
    println("Pessoa: {} - {} - {}", pessoa.nome, pessoa.idade, pessoa.email);
    
    // Modificar campo mutável
    let mut produto = Produto {
        nome: "Notebook",
        preco: 2500.00,
        quantidade: 10,
    };
    
    produto.quantidade = produto.quantidade - 1;
    println("Estoque: {}", produto.quantidade);
}
```

---

## 📌 Enums (Tipos Algébricos)

```astra
enum Resultado {
    Sucesso(i32),
    Erro(str),
    Processando,
}

enum Dia {
    Domingo,
    Segunda,
    Terca,
    Quarta,
    Quinta,
    Sexta,
    Sabado,
}

fn main() {
    // Enum básico
    let dia = Dia::Quarta;
    
    match dia {
        Dia::Domingo | Dia::Sabado => println("Final de semana!"),
        _ => println("Dia útil"),
    }
    
    // Enum com valores
    let resultado = Resultado::Sucesso(42);
    
    match resultado {
        Resultado::Sucesso(val) => println("Sucesso: {}", val),
        Resultado::Erro(msg) => println("Erro: {}", msg),
        Resultado::Processando => println("Processando..."),
    }
}
```

---

## 📌 Set (Conjuntos)

```astra
// Implementação básica de Set
struct Set<T> {
    elementos: [T; 100],
    tamanho: usize,
}

impl<T> Set<T> {
    fn new() -> Set<T> {
        Set {
            elementos: [],  // inicialização vazia
            tamanho: 0,
        }
    }
    
    fn contains(&self, elem: &T) -> bool {
        // Busca linear - O(n)
        for i in 0..self.tamanho {
            if self.elementos[i] == *elem {
                return true;
            }
        }
        false
    }
    
    fn add(&mut self, elem: T) {
        // Inserção - O(n) no pior caso
        if !self.contains(&elem) {
            self.elementos[self.tamanho] = elem;
            self.tamanho = self.tamanho + 1;
        }
    }
    
    fn size(&self) -> usize {
        self.tamanho
    }
}

fn main() {
    let mut conjunto = Set::new();
    
    conjunto.add(1);
    conjunto.add(2);
    conjunto.add(3);
    conjunto.add(1);  // Duplicado - não adiciona
    
    println("Tamanho: {}", conjunto.size());
    println("Contém 2: {}", conjunto.contains(&2));
    println("Contém 5: {}", conjunto.contains(&5));
}
```

### Complexidade Set

| Operação | Complexidade |
|----------|--------------|
| Inserção | O(n) |
| Busca | O(n) |
| Remoção | O(n) |

---

## 📌 Map (Dicionário)

```astra
// Implementação básica de Map
struct Map<K, V> {
    chaves: [K; 100],
    valores: [V; 100],
    tamanho: usize,
}

impl<K, V> Map<K, V> {
    fn new() -> Map<K, V> {
        Map {
            chaves: [],
            valores: [],
            tamanho: 0,
        }
    }
    
    fn get(&self, chave: &K) -> Option<&V> {
        // Busca linear - O(n)
        for i in 0..self.tamanho {
            if self.chaves[i] == *chave {
                return Some(&self.valores[i]);
            }
        }
        None
    }
    
    fn put(&mut self, chave: K, valor: V) {
        // Busca para atualizar - O(n)
        for i in 0..self.tamanho {
            if self.chaves[i] == chave {
                self.valores[i] = valor;
                return;
            }
        }
        
        // Inserção - O(1)
        self.chaves[self.tamanho] = chave;
        self.valores[self.tamanho] = valor;
        self.tamanho = self.tamanho + 1;
    }
}

fn main() {
    let mut mapa = Map::new();
    
    mapa.put("nome", "João");
    mapa.put("idade", 30);
    mapa.put("cidade", "São Paulo");
    
    println("Nome: {}", mapa.get(&"nome").unwrap());
    println("Idade: {}", mapa.get(&"idade").unwrap());
    
    // Atualizar
    mapa.put("idade", 31);
    println("Nova idade: {}", mapa.get(&"idade").unwrap());
}
```

### Complexidade Map

| Operação | Complexidade Média | Pior Caso |
|----------|-------------------|-----------|
| Inserção | O(1) | O(n) |
| Busca | O(1) | O(n) |
| Remoção | O(1) | O(n) |

---

## 📌 Linked List (Lista Encadeada)

```astra
// Implementação de Lista Encadeada
struct Node<T> {
    valor: T,
    proximo: &Node<T>,  // ou null
}

struct LinkedList<T> {
    cabeca: &Node<T>,
    tamanho: usize,
}

impl<T> LinkedList<T> {
    fn new() -> LinkedList<T> {
        LinkedList {
            cabeca: null,
            tamanho: 0,
        }
    }
    
    fn add_first(&mut self, valor: T) {
        // O(1) - Inserção no início
        let novo = Node {
            valor: valor,
            proximo: self.cabeca,
        };
        self.cabeca = novo;
        self.tamanho = self.tamanho + 1;
    }
    
    fn get(&self, indice: usize) -> Option<&T> {
        // O(n) - Busca
        if indice >= self.tamanho {
            return None;
        }
        
        let mut atual = self.cabeca;
        for i in 0..indice {
            atual = atual.proximo;
        }
        Some(&atual.valor)
    }
    
    fn size(&self) -> usize {
        self.tamanho
    }
}

fn main() {
    let mut lista = LinkedList::new();
    
    lista.add_first(3);
    lista.add_first(2);
    lista.add_first(1);
    
    println("Tamanho: {}", lista.size());
    println("Índice 0: {}", lista.get(0).unwrap());
    println("Índice 1: {}", lista.get(1).unwrap());
    println("Índice 2: {}", lista.get(2).unwrap());
}
```

### Complexidade Linked List

| Operação | Complexidade |
|----------|--------------|
| Inserção no início | O(1) |
| Inserção no meio | O(n) |
| Busca | O(n) |
| Remoção | O(n) |

---

## 📌 Resumo de Complexidade

| Estrutura | Acesso | Inserção | Busca | Remoção |
|-----------|--------|----------|-------|---------|
| Array | O(1) | O(n) | O(n) | O(n) |
| Linked List | O(n) | O(1)* | O(n) | O(n) |
| HashMap | O(1)** | O(1)** | O(1)** | O(1)** |
| Set | O(1)** | O(1)** | O(1)** | O(1)** |

*No início
**Média - pior caso O(n)

---

*Documento faz parte da documentação oficial da linguagem AstraLang*
