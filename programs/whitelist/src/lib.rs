use anchor_lang::prelude::*;

// ID del Solana Program — se llena automáticamente con "build"
declare_id!("Ex1ZeJiB92fotwuJoj4RScdMeXQQFESr8Se4uBkmxBmK");

#[program]
pub mod whitelist {
    use super::*;

    //////////////////////////// Instrucción: Crear Evento /////////////////////////////////////
    /*
    Crea una PDA de tipo Evento. Esta cuenta almacena el nombre del evento,
    la lista blanca (wallets permitidas) y la lista negra (wallets baneadas).

    La PDA se deriva con:
        * string "whitelist"
        * wallet address del owner

    Parámetros de entrada:
        * nombre -> nombre del evento -> String
    */
    pub fn crear_evento(context: Context<NuevoEvento>, nombre: String) -> Result<()> {
        let owner_id = context.accounts.owner.key();
        msg!("Creando evento '{}' con owner: {}", nombre, owner_id);

        context.accounts.evento.set_inner(Evento {
            owner: owner_id,
            nombre,
            lista_blanca: Vec::new(),
            lista_negra: Vec::new(),
        });

        Ok(())
    }

    //////////////////////////// Instrucción: Ver Evento /////////////////////////////////////
    /*
    Muestra en el log los datos generales del evento:
    nombre, owner y cantidad de wallets en cada lista.
    */
    pub fn ver_evento(context: Context<GestionarLista>) -> Result<()> {
        require!(
            context.accounts.evento.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let evento = &context.accounts.evento;
        msg!("=== Evento: {} ===", evento.nombre);
        msg!("Owner: {}", evento.owner);
        msg!(
            "Lista Blanca ({} wallets): {:?}",
            evento.lista_blanca.len(),
            evento.lista_blanca
        );
        msg!(
            "Lista Negra ({} wallets): {:?}",
            evento.lista_negra.len(),
            evento.lista_negra
        );

        Ok(())
    }

    //////////////////////////// Instrucciones: Lista Blanca /////////////////////////////////////

    /*
    Agrega una wallet a la lista blanca del evento.
    Error si la wallet ya existe en la lista blanca, si la lista está llena
    o si la wallet está en la lista negra.

    Parámetros de entrada:
        * wallet -> llave pública de la wallet a agregar -> Pubkey
    */
    pub fn agregar_lista_blanca(context: Context<GestionarLista>, wallet: Pubkey) -> Result<()> {
        require!(
            context.accounts.evento.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let evento = &mut context.accounts.evento;

        // Verificar que no esté en la lista negra
        require!(
            !evento.lista_negra.contains(&wallet),
            Errores::WalletEnListaNegra
        );

        // Verificar que no esté ya en la lista blanca
        require!(
            !evento.lista_blanca.contains(&wallet),
            Errores::WalletYaEnLista
        );

        // Verificar límite de la lista
        require!(evento.lista_blanca.len() < 100, Errores::ListaLlena);

        evento.lista_blanca.push(wallet);
        msg!(
            "Wallet {} agregada a la lista blanca del evento '{}'",
            wallet,
            evento.nombre
        );

        Ok(())
    }

    /*
    Elimina una wallet de la lista blanca del evento.
    Error si la wallet no existe en la lista.

    Parámetros de entrada:
        * wallet -> llave pública de la wallet a eliminar -> Pubkey
    */
    pub fn eliminar_lista_blanca(context: Context<GestionarLista>, wallet: Pubkey) -> Result<()> {
        require!(
            context.accounts.evento.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let lista = &mut context.accounts.evento.lista_blanca;

        for i in 0..lista.len() {
            if lista[i] == wallet {
                lista.remove(i);
                msg!("Wallet {} eliminada de la lista blanca", wallet);
                return Ok(());
            }
        }

        Err(Errores::WalletNoEncontrada.into())
    }

    /*
    Muestra en el log todas las wallets de la lista blanca.
    */
    pub fn ver_lista_blanca(context: Context<GestionarLista>) -> Result<()> {
        require!(
            context.accounts.evento.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let evento = &context.accounts.evento;
        msg!(
            "Lista Blanca del evento '{}' ({} wallets): {:#?}",
            evento.nombre,
            evento.lista_blanca.len(),
            evento.lista_blanca
        );

        Ok(())
    }

    //////////////////////////// Instrucciones: Lista Negra /////////////////////////////////////

    /*
    Agrega una wallet a la lista negra del evento.
    Error si la wallet ya existe en la lista negra o si la lista está llena.
    Si la wallet estaba en la lista blanca, la elimina automáticamente.

    Parámetros de entrada:
        * wallet -> llave pública de la wallet a banear -> Pubkey
    */
    pub fn agregar_lista_negra(context: Context<GestionarLista>, wallet: Pubkey) -> Result<()> {
        require!(
            context.accounts.evento.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let evento = &mut context.accounts.evento;

        // Verificar que no esté ya en la lista negra
        require!(
            !evento.lista_negra.contains(&wallet),
            Errores::WalletYaEnLista
        );

        // Verificar límite de la lista
        require!(evento.lista_negra.len() < 100, Errores::ListaLlena);

        // Si la wallet estaba en lista blanca, la removemos automáticamente
        if let Some(pos) = evento.lista_blanca.iter().position(|w| *w == wallet) {
            evento.lista_blanca.remove(pos);
            msg!(
                "Wallet {} removida de lista blanca y movida a lista negra",
                wallet
            );
        }

        evento.lista_negra.push(wallet);
        msg!(
            "Wallet {} agregada a la lista negra del evento '{}'",
            wallet,
            evento.nombre
        );

        Ok(())
    }

    /*
    Elimina una wallet de la lista negra del evento.
    Error si la wallet no existe en la lista.

    Parámetros de entrada:
        * wallet -> llave pública de la wallet a desbanear -> Pubkey
    */
    pub fn eliminar_lista_negra(context: Context<GestionarLista>, wallet: Pubkey) -> Result<()> {
        require!(
            context.accounts.evento.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let lista = &mut context.accounts.evento.lista_negra;

        for i in 0..lista.len() {
            if lista[i] == wallet {
                lista.remove(i);
                msg!("Wallet {} eliminada de la lista negra", wallet);
                return Ok(());
            }
        }

        Err(Errores::WalletNoEncontrada.into())
    }

    /*
    Muestra en el log todas las wallets de la lista negra.
    */
    pub fn ver_lista_negra(context: Context<GestionarLista>) -> Result<()> {
        require!(
            context.accounts.evento.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let evento = &context.accounts.evento;
        msg!(
            "Lista Negra del evento '{}' ({} wallets): {:#?}",
            evento.nombre,
            evento.lista_negra.len(),
            evento.lista_negra
        );

        Ok(())
    }

    //////////////////////////// Instrucción: Mover Wallet (Update) /////////////////////////////////////
    /*
    Mueve una wallet entre listas como operación de actualización (Update):
        * Si la wallet está en lista blanca → la mueve a lista negra (banear)
        * Si la wallet está en lista negra → la mueve a lista blanca (rehabilitar)
        * Error si la wallet no está en ninguna lista

    Solo el owner puede ejecutar esta instrucción.

    Parámetros de entrada:
        * wallet -> llave pública de la wallet a mover -> Pubkey
    */
    pub fn mover_wallet(context: Context<GestionarLista>, wallet: Pubkey) -> Result<()> {
        require!(
            context.accounts.evento.owner == context.accounts.owner.key(),
            Errores::NoEresElOwner
        );

        let evento = &mut context.accounts.evento;

        // Caso 1: Está en lista blanca → mover a negra
        if let Some(pos) = evento.lista_blanca.iter().position(|w| *w == wallet) {
            evento.lista_blanca.remove(pos);
            require!(evento.lista_negra.len() < 100, Errores::ListaLlena);
            evento.lista_negra.push(wallet);
            msg!(
                "Wallet {} movida: lista blanca → lista negra (baneada)",
                wallet
            );
            return Ok(());
        }

        // Caso 2: Está en lista negra → mover a blanca
        if let Some(pos) = evento.lista_negra.iter().position(|w| *w == wallet) {
            evento.lista_negra.remove(pos);
            require!(evento.lista_blanca.len() < 100, Errores::ListaLlena);
            evento.lista_blanca.push(wallet);
            msg!(
                "Wallet {} movida: lista negra → lista blanca (rehabilitada)",
                wallet
            );
            return Ok(());
        }

        // Caso 3: No está en ninguna lista
        Err(Errores::WalletNoEncontrada.into())
    }

    //////////////////////////// Instrucción: Verificar Acceso /////////////////////////////
    /*
    Verifica el estado de acceso de una wallet para el evento.
    Cualquiera puede llamar esta instrucción (no requiere ser el owner).

    Lógica de verificación:
        1. Si wallet ∈ lista_negra → Baneado
        2. Si wallet ∈ lista_blanca → Permitido
        3. Caso contrario → Desconocido

    Parámetros de entrada:
        * wallet -> llave pública de la wallet a verificar -> Pubkey
    */
    pub fn verificar_acceso(context: Context<ConsultarEvento>, wallet: Pubkey) -> Result<()> {
        let evento = &context.accounts.evento;

        if evento.lista_negra.contains(&wallet) {
            msg!(
                "Acceso para wallet {}: BANEADO — no puede asistir al evento '{}'",
                wallet,
                evento.nombre
            );
        } else if evento.lista_blanca.contains(&wallet) {
            msg!(
                "Acceso para wallet {}: PERMITIDO — puede asistir al evento '{}'",
                wallet,
                evento.nombre
            );
        } else {
            msg!(
                "Acceso para wallet {}: DESCONOCIDO — no está en ninguna lista del evento '{}'",
                wallet,
                evento.nombre
            );
        }

        Ok(())
    }
}

//////////////////////////// Códigos de Error /////////////////////////////////////
#[error_code]
pub enum Errores {
    #[msg("Error: no eres el propietario del evento que deseas modificar")]
    NoEresElOwner,
    #[msg("Error: la wallet ya existe en la lista")]
    WalletYaEnLista,
    #[msg("Error: la wallet no fue encontrada en ninguna lista")]
    WalletNoEncontrada,
    #[msg("Error: no se puede agregar a lista blanca una wallet que está en la lista negra")]
    WalletEnListaNegra,
    #[msg("Error: la lista ha alcanzado el límite máximo de 100 wallets")]
    ListaLlena,
}

//////////////////////////// Struct: Evento (Cuenta PDA) /////////////////////////////////////
/*
Cuenta principal del programa. Se almacena on-chain como una PDA derivada de:
    * string "whitelist"
    * wallet address del owner
*/
#[account]
#[derive(InitSpace)]
pub struct Evento {
    pub owner: Pubkey, // 32 bytes — propietario del evento

    #[max_len(80)]
    pub nombre: String, // nombre del evento (máx. 80 chars)

    #[max_len(100)]
    pub lista_blanca: Vec<Pubkey>, // wallets con acceso permitido (máx. 100)

    #[max_len(100)]
    pub lista_negra: Vec<Pubkey>, // wallets baneadas del evento (máx. 100)
}

//////////////////////////// Contextos de Cuentas /////////////////////////////////////

/*
NuevoEvento — usado por: crear_evento
Inicializa la PDA del evento.
*/
#[derive(Accounts)]
pub struct NuevoEvento<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init,
        payer = owner,
        space = Evento::INIT_SPACE + 8,
        seeds = [b"whitelist", owner.key().as_ref()],
        bump
    )]
    pub evento: Account<'info, Evento>,

    pub system_program: Program<'info, System>,
}

/*
GestionarLista — usado por: ver_evento, agregar/eliminar/ver lista_blanca y lista_negra
Permite leer y modificar un evento existente.
El owner es quien firmará la transacción.
*/
#[derive(Accounts)]
pub struct GestionarLista<'info> {
    pub owner: Signer<'info>,

    #[account(
        mut,
        seeds = [b"whitelist", owner.key().as_ref()],
        bump
    )]
    pub evento: Account<'info, Evento>,
}

/*
ConsultarEvento — usado por: verificar_acceso
Lectura pública: cualquier wallet puede consultar el estado de acceso.
No requiere firma del owner.
*/
#[derive(Accounts)]
#[instruction(wallet: Pubkey)]
pub struct ConsultarEvento<'info> {
    /// CHECK: Solo lectura, cualquier wallet puede consultar
    pub caller: UncheckedAccount<'info>,

    #[account(
        seeds = [b"whitelist", evento.owner.as_ref()],
        bump
    )]
    pub evento: Account<'info, Evento>,
}
