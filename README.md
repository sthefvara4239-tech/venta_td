# Punto de venta con Solana

Punto de venta web con montos en pesos mexicanos (MXN) y cobro con Solana en **devnet** (red de pruebas, sin dinero real).

## Funciones
- Agregar y borrar productos
- Carrito con total en pesos
- Cobro con código QR (Solana Pay) o con la extensión Phantom
- Verificación del pago en la blockchain e historial de ventas

## Programa en Solana
El código está en `programa/lib.rs` (Rust + Anchor). La instrucción `pagar` transfiere el pago al comercio y emite el evento `VentaPagada`. La usa el botón de Phantom cuando `PROGRAM_ID` está configurado en `index.html`; el cobro con QR hace una transferencia directa.

## Tecnologías
HTML, CSS, JavaScript, `@solana/web3.js` y `qrcodejs`.

## Uso
1. En Phantom, activa Testnet Mode y elige Solana Devnet.
2. Pega la dirección de la wallet que recibirá los pagos.
3. Ajusta el tipo de cambio (pesos por 1 SOL; el valor inicial es de ejemplo).
4. Con otra cuenta que tenga SOL de prueba (https://faucet.solana.com), paga la compra.

## Limitaciones
Es un prototipo. Los productos y ventas se guardan solo en el navegador, y un cobro pendiente se pierde al recargar la página.
