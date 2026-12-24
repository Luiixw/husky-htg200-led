# Husky HTG200 LED

App em Rust (egui/eframe) para controlar os LEDs do teclado **Husky Anchorage HTG200** (ABNT2, RGB, VID_320F&PID_5016) no Windows, falando direto com o HID do teclado (sem driver).

## Recursos

- Efeitos de iluminação (9 efeitos) com velocidade, direção e brilho.
- Cor por tecla, seleção (Tudo/Inverter/drag com Ctrl), ligar/desligar por tecla.
- Páginas: Início, Teclas & Luz, Perfis (salvar/carregar em `profiles/`).
- Layout ABNT2 com mapa de 126 LEDs calibrado.
- Tema cyberpunk-minimalista, fontes Orbitron/Rajdhani.
- Thread de fundo mantém o frame enviado (~10 fps) mesmo com o app minimizado.

## Requisitos

- Windows x64
- Rust (toolchain estável) — `cargo`
- Teclado conectado por cabo USB

## Compilar e rodar

```powershell
cargo build --release
.\target\release\husky_rs.exe
```

Rodar a partir da pasta do projeto (os assets são relativos):

```powershell
cd husky-htg200-led
.\target\release\husky_rs.exe
```

## Estrutura

- `src/main.rs` — entrada, backend wgpu (o driver OpenGL da AMD crashava).
- `src/ui.rs` — UI egui, thread de envio de fundo, Drop.
- `src/transport.rs` — protocolo HID (pacotes de 64 B, comandos 0x01/0x02/0x06/0x09/0x12).
- `src/effects.rs` — motor de efeitos.
- `src/layout.rs` — mapa tecla→LED (126 LEDs), geometria.
- `src/profiles.rs` — salvar/carregar perfis em JSON.
- `assets/` — imagens e fontes.
- `imagens_layout.json` — posições das imagens da UI (salvo pelo botão Confirmar).

## Observações

- A rodinha (LEDs 17–20) nunca recebe comandos deste app; os bytes 51..62 do frame DIRECT são pulados.
- Persistência das cores após fechar o app: em investigação (o comando 0x09 gravado no firmware causou reset para o padrão de fábrica). (Resolvido em partes)
