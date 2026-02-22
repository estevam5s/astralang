# 5️⃣ Programação Orientada a Objetos (OOP)

## 📌 Entities (Classes)

### Definição de Entity

```astra
entity Pessoa {
    nome: str,
    idade: i32,
    email: str,
    
    // Construtor
    fn new(nome: str, idade: i32, email: str) -> Self {
        Self { nome, idade, email }
    }
    
    // Método de instância
    fn apresentar(&self) -> str {
        "Olá, meu nome é " + self.nome
    }
    
    // Método estático
    fn criar_infantil(nome: str) -> Self {
        Self { nome: nome, idade: 0, email: "" }
    }
}

fn main() {
    let pessoa = Pessoa::new("João", 30, "joao@email.com");
    println("{}", pessoa.apresentar());
}
```

---

## 📌 4 Pilares OOP

### 1. Encapsulamento

```astra
entity ContaBancaria {
    // Campos privados
    saldo: f64,
    titular: str,
    
    pub fn new(titular: str) -> Self {
        Self { saldo: 0.0, titular: titular }
    }
    
    // Getter público
    pub fn get_saldo(&self) -> f64 {
        self.saldo
    }
    
    // Método público para modificar
    pub fn depositar(&mut self, valor: f64) {
        if valor > 0.0 {
            self.saldo = self.saldo + valor;
            println("Depositado: {}", valor);
        }
    }
    
    pub fn sacar(&mut self, valor: f64) -> bool {
        if valor <= self.saldo {
            self.saldo = self.saldo - valor;
            return true;
        }
        false
    }
}

fn main() {
    let mut conta = ContaBancaria::new("Maria");
    conta.depositar(1000.0);
    println("Saldo: {}", conta.get_saldo());
}
```

### 2. Herança

```astra
entity Animal {
    nome: str,
    idade: i32,
    
    fn new(nome: str, idade: i32) -> Self {
        Self { nome, idade }
    }
    
    fn fazer_som(&self) -> str {
        "Som genérico"
    }
    
    fn info(&self) -> str {
        self.nome + " - " + self.idade.to_string() + " anos"
    }
}

entity Cao inherits Animal {
    raca: str,
    
    fn new(nome: str, idade: i32, raca: str) -> Self {
        Self { nome: nome, idade: idade, raca: raca }
    }
    
    // Override
    fn fazer_som(&self) -> str {
        "Au au!"
    }
    
    fn buscar(&self) -> str {
        self.nome + " buscou a bola!"
    }
}

fn main() {
    let doguinho = Cao::new("Rex", 3, "Golden Retriever");
    println("{}", doguinho.info());
    println("Som: {}", doguinho.fazer_som());
    println("{}", doguinho.buscar());
}
```

### 3. Polimorfismo

```astra
entity Figura {
    fn area(&self) -> f64 { 0.0 }
    fn perimetro(&self) -> f64 { 0.0 }
}

entity Circulo inherits Figura {
    raio: f64,
    
    fn new(raio: f64) -> Self {
        Self { raio: raio }
    }
    
    fn area(&self) -> f64 {
        3.14159 * self.raio * self.raio
    }
    
    fn perimetro(&self) -> f64 {
        2 * 3.14159 * self.raio
    }
}

entity Retangulo inherits Figura {
    largura: f64,
    altura: f64,
    
    fn new(largura: f64, altura: f64) -> Self {
        Self { largura: largura, altura: altura }
    }
    
    fn area(&self) -> f64 {
        self.largura * self.altura
    }
    
    fn perimetro(&self) -> f64 {
        2 * (self.largura + self.altura)
    }
}

fn main() {
    let figuras: [Figura; 2] = [
        Circulo::new(5.0),
        Retangulo::new(4.0, 6.0),
    ];
    
    for fig in figuras {
        println("Área: {:.2}", fig.area());
    }
}
```

### 4. Abstração

```astra
// Contrato (interface)
contract Printable {
    fn print(&self);
    fn get_info(&self) -> str;
}

entity Funcionario implements Printable {
    nome: str,
    cargo: str,
    salario: f64,
    
    fn new(nome: str, cargo: str, salario: f64) -> Self {
        Self { nome: nome, cargo: cargo, salario: salario }
    }
    
    fn print(&self) {
        println("===Funcionário===");
        println("Nome: {}", self.nome);
        println("Cargo: {}", self.cargo);
    }
    
    fn get_info(&self) -> str {
        self.nome + " - " + self.cargo
    }
}

fn main() {
    let func = Funcionario::new("Ana", "Desenvolvedora", 8000.0);
    func.print();
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*
