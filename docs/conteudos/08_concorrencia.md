# 8️⃣ Concorrência

## 📌 Threads

```astra
fn tarefa(id: i32) {
    println("Thread {} iniciada", id);
}

fn main() {
    println("Main thread iniciada");
    
    spawn tarefa(1);
    spawn tarefa(2);
    spawn tarefa(3);
    
    println("Todas as threads criados!");
}
```

## 📌 Async/Await

```astra
async fn buscar_dados() -> str {
    "Dados obtidos"
}

async fn processar() -> str {
    let dados = await buscar_dados();
    "Processado: " + dados
}

fn main() {
    let resultado = processar();
    println("{}", resultado);
}
```

---

*Documento faz parte da documentação oficial da linguagem AstraLang*
