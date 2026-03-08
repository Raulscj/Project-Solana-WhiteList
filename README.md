# Whitelist en Solana

CRUD de un Solana Program que gestiona **Eventos como PDAs** con lista blanca y lista negra de invitados, desarrollado con Rust y Anchor Framework.

---

## Estructura del proyecto

```
whitelist/
├── src/
│   └── lib.rs              # Programa Anchor (on-chain)
├── tests/
│   └── anchor.test.ts      # Tests de integración (off-chain, TypeScript)
└── README.md
```

### `src/lib.rs` — Programa Anchor

| Elemento | Descripción |
|---|---|
| `Evento` | Struct PDA — almacena nombre, owner, lista blanca y lista negra |
| `NuevoEvento` | Contexto para crear el evento |
| `GestionarLista` | Contexto para modificar listas (requiere owner) |
| `ConsultarEvento` | Contexto de solo lectura (acceso público) |
| `Errores` | Enum con 5 códigos de error personalizados |

#### Las 10 instrucciones

| Instrucción | Params | Quién puede llamarla |
|---|---|---|
| `crear_evento` | `nombre: String` | Owner |
| `ver_evento` | — | Owner |
| `agregar_lista_blanca` | `wallet: Pubkey` | Owner |
| `eliminar_lista_blanca` | `wallet: Pubkey` | Owner |
| `ver_lista_blanca` | — | Owner |
| `agregar_lista_negra` | `wallet: Pubkey` | Owner |
| `eliminar_lista_negra` | `wallet: Pubkey` | Owner |
| `ver_lista_negra` | — | Owner |
| `mover_wallet` | `wallet: Pubkey` | Owner — toggle entre listas |
| `verificar_acceso` | `wallet: Pubkey` | Cualquiera (lectura pública) |

#### PDA del Evento

```
seeds = ["whitelist", owner.pubkey]
```

Cada wallet owner tiene su propio evento aislado.

---

## Requisitos previos

Asegúrate de tener instalado:

- [Rust](https://www.rust-lang.org/tools/install)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools)
- [Anchor CLI](https://www.anchor-lang.com/docs/installation) — `avm install latest && avm use latest`
- [Node.js](https://nodejs.org/) + `yarn` o `npm`

Verifica versiones:

```bash
solana --version
anchor --version
rustc --version
node --version
```

---

## Inicializar el proyecto con Anchor

El proyecto viene sin `Anchor.toml` ni `Cargo.toml` porque su origen es Solana Playground. Inicialízalo con:

```bash
# Crear un proyecto Anchor nuevo en una carpeta vacía
anchor init whitelist-local
cd whitelist-local

# Reemplazar el lib.rs generado con el del proyecto
cp /ruta/a/whitelist/src/lib.rs programs/whitelist-local/src/lib.rs

# Reemplazar el test generado con el del proyecto
cp /ruta/a/whitelist/tests/anchor.test.ts tests/anchor.test.ts
```

> Si ya clonaste este repositorio directamente, salta al paso de instalación de dependencias.

---

## Ejecutar en nodo local de Solana

### 1. Instalar dependencias de Node

```bash
yarn install
# o con npm:
npm install
```

### 2. Configurar la wallet local

```bash
# Ver qué wallet usa Solana CLI por defecto
solana config get

# Si no tienes wallet, genera una
solana-keygen new --outfile ~/.config/solana/id.json

# Apuntar al nodo local
solana config set --url localhost
```

### 3. Build del programa

```bash
anchor build
```

Esto compila el programa en Rust y genera el IDL en `target/idl/`.

### 4. Ejecutar los tests (levanta nodo local automáticamente)

```bash
anchor test
```

`anchor test` hace todo automáticamente:
1. Levanta un **nodo local de Solana** (`solana-test-validator`)
2. Despliega el programa compilado
3. Ejecuta los tests en `tests/anchor.test.ts`
4. Apaga el nodo al terminar

### 4b. Si ya tienes el nodo corriendo por separado

```bash
# Terminal 1 — levantar el nodo local
solana-test-validator --reset

# Terminal 2 — deploy + test (sin levantar otro nodo)
anchor test --skip-local-validator
```

### Airdrop de SOL para transacciones (si la wallet queda sin fondos)

```bash
solana airdrop 2
```

---

## Output esperado de los tests

```
Whitelist
  ✅ T1: crear_evento — inicializa el PDA con listas vacías
  ✅ T2: agregar_lista_blanca — agrega wallet de invitado
  ✅ T3: agregar_lista_blanca (duplicado) — debe fallar con WalletYaEnLista
  ✅ T4: agregar_lista_negra — agrega wallet baneada
  ✅ T5: agregar_lista_blanca (wallet en negra) — debe fallar con WalletEnListaNegra
  ✅ T6: mover_wallet — mueve wallet de lista blanca a negra
  ✅ T7: mover_wallet — mueve wallet de lista negra a blanca
  ✅ T8: mover_wallet (desconocida) — debe fallar con WalletNoEncontrada
  ✅ T9: verificar_acceso — wallet en lista blanca → PERMITIDO
  ✅ T10: verificar_acceso — wallet en lista negra → BANEADO
  ✅ T11: verificar_acceso — wallet no registrada → DESCONOCIDO
  ✅ T12: eliminar_lista_blanca — elimina wallet de invitado
  ✅ T13: eliminar_lista_negra — elimina wallet baneada

13 passing
```

---

## Códigos de error

| Código | Mensaje |
|---|---|
| `NoEresElOwner` | No eres el propietario del evento |
| `WalletYaEnLista` | La wallet ya existe en la lista |
| `WalletNoEncontrada` | La wallet no fue encontrada en ninguna lista |
| `WalletEnListaNegra` | No se puede agregar a blanca una wallet en negra |
| `ListaLlena` | La lista alcanzó el límite máximo de 100 wallets |