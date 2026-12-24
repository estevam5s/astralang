# Referência Rápida - AstraLang

## Comandos do Compilador

```bash
astrac build <arquivo>     # Compila arquivo .astra
astrac run <arquivo>      # Compila e executa
astrac check <arquivo>    # Verifica erros sem compilar
astrac fmt                # Formata código
astrac doc                # Gera documentação
astrac test               # Executa testes
astrac new <nome>        # Cria novo projeto
astrac --version         # Versão do compilador
```

## Palavras Reservadas

```
fn      let     mut     const   if      else    match   loop
for     while   break   continue   return  struct  enum    trait
impl    module  use     pub      priv    native  async   await
try     catch   throw   assert   defer  where   self    Self
super   crate   extern  as      in      static  class  virtual
contract
```

## Tipos Primitivos

```
Inteiros:     i8  i16  i32  i64  i128
Unsigned:     u8  u16  u32  u64  u128
Float:        f32  f64
Outros:       bool  char  str  String
```

## Operadores

```
Aritméticos:  +  -  *  /  %
Comparação:    ==  !=  >  <  >=  <=
Lógicos:       &&  ||  !
Bitwise:       &  |  ^  <<  >>
Atribuição:    =  +=  -=  *=  /=  %=
Referência:    &  &mut  *
```

## Estruturas de Controle

```astra
// If
if cond { } else { }

// Match
match x {
    1 => ...
    _ => ...
}

// Loop
loop { }
while cond { }
for x in collection { }

// Try-Catch
try {
    // código
} catch(e) {
    // tratamento
}
```

## Modificadores de Tipos

```
pub         - Público (exportado)
priv        - Privado
mut         - Mutável
static      - Estático
const       - Constante
native      - Função externa
async       - Assíncrono
virtual     - Virtual
```

## Atributos

```astra
#[test]           - Função de teste
#[inline]         - Inline hint
#[deprecated]     - Marcado como obsoleto
#[no_mangle]      - Não renomear símbolo
#[extern]         - Função externa
```

## Formatação de Strings

```
{}          - Display
{:?}        - Debug
{:b}        - Binário
{:x}        - Hexadecimal
{:o}        - Octal
{:e}        - Notação científica
{:.2}       - 2 casas decimais
{:05}       - Preencher com zeros
{:>10}      - Alinhar à direita
{:<10}      - Alinhar à esquerda
{:^10}      - Centralizar
```

## Stdlib Commonly Used

```astra
use std::io;
use std::fs;
use std::string::String;
use std::vec::Vec;
use std::collections::HashMap;
```

## Conversão de Tipos

```astra
// Para String
x.to_string()
format!("{}", x)

// Parse
"42".parse::<i32>()
i32::from(x)

// Cast
x as i32
```

## Funções Úteis

```astra
.len()         - Comprimento
.push()        - Adicionar elemento
.pop()         - Remover último
.contains()    - Verificar elemento
.split()       - Dividir string
.join()        - Juntar array
.map()         - Transformar elementos
.filter()      - Filtrar elementos
.reduce()      - Reduzir a um valor
```

## Código Padrão

```astra
// Hello World
fn main() {
    println("Hello, World!");
}

// Função
fn add(a: i32, b: i32) -> i32 {
    a + b
}

// Struct
struct Point {
    x: f64,
    y: f64,
}

// Enum
enum Result {
    Ok(T),
    Err(E),
}

// Trait
trait Printable {
    fn print(&self);
}
```
