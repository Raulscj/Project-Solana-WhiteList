import * as anchor from "@coral-xyz/anchor";
import { PublicKey, Keypair, SystemProgram } from "@solana/web3.js";
import assert from "assert";

describe("Whitelist", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  // anchor.workspace.Whitelist se resuelve en runtime desde el IDL generado
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  const program: any = anchor.workspace.Whitelist;
  const owner = provider.wallet;

  // Derivar PDA: seeds = ["whitelist", owner.pubkey]
  const [eventoPDA] = PublicKey.findProgramAddressSync(
    [Buffer.from("whitelist"), owner.publicKey.toBuffer()],
    program.programId,
  );

  const walletInvitado = Keypair.generate();
  const walletBaneado = Keypair.generate();
  const walletDesconocida = Keypair.generate();

  // ─── T1: crear_evento ────────────────────────────────────────────────────
  it("T1: crear_evento — inicializa el PDA con listas vacías", async () => {
    await program.methods
      .crearEvento("Hackathon Solana 2025")
      .accounts({
        owner: owner.publicKey,
        evento: eventoPDA,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const cuenta = await program.account.evento.fetch(eventoPDA);
    assert.strictEqual(cuenta.nombre, "Hackathon Solana 2025");
    assert.ok(cuenta.owner.equals(owner.publicKey));
    assert.strictEqual(cuenta.listaBlanca.length, 0);
    assert.strictEqual(cuenta.listaNegra.length, 0);
    console.log("✅ Evento creado con listas vacías");
  });

  // ─── T2: agregar_lista_blanca ─────────────────────────────────────────────
  it("T2: agregar_lista_blanca — agrega wallet de invitado", async () => {
    await program.methods
      .agregarListaBlanca(walletInvitado.publicKey)
      .accounts({ owner: owner.publicKey, evento: eventoPDA })
      .rpc();

    const cuenta = await program.account.evento.fetch(eventoPDA);
    assert.strictEqual(cuenta.listaBlanca.length, 1);
    assert.ok(cuenta.listaBlanca[0].equals(walletInvitado.publicKey));
    console.log("✅ Wallet agregada a lista blanca");
  });

  // ─── T3: duplicado en lista blanca → error ────────────────────────────────
  it("T3: agregar_lista_blanca (duplicado) — debe fallar con WalletYaEnLista", async () => {
    try {
      await program.methods
        .agregarListaBlanca(walletInvitado.publicKey)
        .accounts({ owner: owner.publicKey, evento: eventoPDA })
        .rpc();
      assert.fail("Debería haber fallado con WalletYaEnLista");
    } catch (err: any) {
      assert.ok(err.message.includes("WalletYaEnLista"));
      console.log("✅ Error WalletYaEnLista lanzado correctamente");
    }
  });

  // ─── T4: agregar_lista_negra ───────────────────────────────────────────────
  it("T4: agregar_lista_negra — agrega wallet baneada", async () => {
    await program.methods
      .agregarListaNegra(walletBaneado.publicKey)
      .accounts({ owner: owner.publicKey, evento: eventoPDA })
      .rpc();

    const cuenta = await program.account.evento.fetch(eventoPDA);
    assert.strictEqual(cuenta.listaNegra.length, 1);
    assert.ok(cuenta.listaNegra[0].equals(walletBaneado.publicKey));
    console.log("✅ Wallet agregada a lista negra");
  });

  // ─── T5: wallet en negra no puede ir a blanca → error ────────────────────
  it("T5: agregar_lista_blanca (wallet en negra) — debe fallar con WalletEnListaNegra", async () => {
    try {
      await program.methods
        .agregarListaBlanca(walletBaneado.publicKey)
        .accounts({ owner: owner.publicKey, evento: eventoPDA })
        .rpc();
      assert.fail("Debería haber fallado con WalletEnListaNegra");
    } catch (err: any) {
      assert.ok(err.message.includes("WalletEnListaNegra"));
      console.log("✅ Error WalletEnListaNegra lanzado correctamente");
    }
  });

  // ─── T6: mover_wallet — blanca → negra ───────────────────────────────────
  it("T6: mover_wallet — mueve wallet de lista blanca a negra", async () => {
    await program.methods
      .moverWallet(walletInvitado.publicKey)
      .accounts({ owner: owner.publicKey, evento: eventoPDA })
      .rpc();

    const cuenta = await program.account.evento.fetch(eventoPDA);
    const enBlanca = cuenta.listaBlanca.some((w: PublicKey) =>
      w.equals(walletInvitado.publicKey),
    );
    const enNegra = cuenta.listaNegra.some((w: PublicKey) =>
      w.equals(walletInvitado.publicKey),
    );
    assert.strictEqual(enBlanca, false);
    assert.strictEqual(enNegra, true);
    console.log("✅ mover_wallet: blanca → negra OK");
  });

  // ─── T7: mover_wallet — negra → blanca ───────────────────────────────────
  it("T7: mover_wallet — mueve wallet de lista negra a blanca", async () => {
    await program.methods
      .moverWallet(walletInvitado.publicKey)
      .accounts({ owner: owner.publicKey, evento: eventoPDA })
      .rpc();

    const cuenta = await program.account.evento.fetch(eventoPDA);
    const enBlanca = cuenta.listaBlanca.some((w: PublicKey) =>
      w.equals(walletInvitado.publicKey),
    );
    const enNegra = cuenta.listaNegra.some((w: PublicKey) =>
      w.equals(walletInvitado.publicKey),
    );
    assert.strictEqual(enBlanca, true);
    assert.strictEqual(enNegra, false);
    console.log("✅ mover_wallet: negra → blanca OK");
  });

  // ─── T8: mover_wallet — wallet no registrada → error ─────────────────────
  it("T8: mover_wallet (desconocida) — debe fallar con WalletNoEncontrada", async () => {
    try {
      await program.methods
        .moverWallet(walletDesconocida.publicKey)
        .accounts({ owner: owner.publicKey, evento: eventoPDA })
        .rpc();
      assert.fail("Debería haber fallado con WalletNoEncontrada");
    } catch (err: any) {
      assert.ok(err.message.includes("WalletNoEncontrada"));
      console.log("✅ Error WalletNoEncontrada lanzado correctamente");
    }
  });

  // ─── T9: verificar_acceso → PERMITIDO ─────────────────────────────────────
  it("T9: verificar_acceso — PERMITIDO", async () => {
    const tx = await program.methods
      .verificarAcceso(walletInvitado.publicKey)
      .accounts({ caller: owner.publicKey, evento: eventoPDA })
      .rpc();
    console.log(`✅ verificar_acceso PERMITIDO — tx: ${tx}`);
  });

  // ─── T10: verificar_acceso → BANEADO ──────────────────────────────────────
  it("T10: verificar_acceso — BANEADO", async () => {
    const tx = await program.methods
      .verificarAcceso(walletBaneado.publicKey)
      .accounts({ caller: owner.publicKey, evento: eventoPDA })
      .rpc();
    console.log(`✅ verificar_acceso BANEADO — tx: ${tx}`);
  });

  // ─── T11: verificar_acceso → DESCONOCIDO ──────────────────────────────────
  it("T11: verificar_acceso — DESCONOCIDO", async () => {
    const tx = await program.methods
      .verificarAcceso(walletDesconocida.publicKey)
      .accounts({ caller: owner.publicKey, evento: eventoPDA })
      .rpc();
    console.log(`✅ verificar_acceso DESCONOCIDO — tx: ${tx}`);
  });

  // ─── T12: eliminar_lista_blanca ───────────────────────────────────────────
  it("T12: eliminar_lista_blanca", async () => {
    await program.methods
      .eliminarListaBlanca(walletInvitado.publicKey)
      .accounts({ owner: owner.publicKey, evento: eventoPDA })
      .rpc();

    const cuenta = await program.account.evento.fetch(eventoPDA);
    const existe = cuenta.listaBlanca.some((w: PublicKey) =>
      w.equals(walletInvitado.publicKey),
    );
    assert.strictEqual(existe, false);
    console.log("✅ Wallet eliminada de lista blanca");
  });

  // ─── T13: eliminar_lista_negra ────────────────────────────────────────────
  it("T13: eliminar_lista_negra", async () => {
    await program.methods
      .eliminarListaNegra(walletBaneado.publicKey)
      .accounts({ owner: owner.publicKey, evento: eventoPDA })
      .rpc();

    const cuenta = await program.account.evento.fetch(eventoPDA);
    const existe = cuenta.listaNegra.some((w: PublicKey) =>
      w.equals(walletBaneado.publicKey),
    );
    assert.strictEqual(existe, false);
    console.log("✅ Wallet eliminada de lista negra");
  });
});
