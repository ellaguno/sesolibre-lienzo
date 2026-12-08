# Prompts de sprites — Fase 2 (más criaturas)

Pedido de la primera usuaria (diciembre 2026): más animales. Esta tanda añade
criaturas pequeñas y medianas, de fondo y de agua, y deja la puerta a la
"varita mágica" que siembra variedad.

## Cómo generar

Igual que en la Fase 0: 1024×1024, PNG, **fondo blanco liso**, un solo sujeto,
vista lateral, sin texto ni marco. Genera 3–4 variantes por criatura y
quédate con 1–2. Guarda como `assets/sprites/raw/<nombre>_<nn>.png` y anota
modelo y fecha en `registro.md`. Yo recorto con `tools/cut_sprite.py`.

Las criaturas "de fondo" conviene pedirlas **vistas ligeramente desde arriba
y de lado**, apoyadas, para que sobre el papel se lean pegadas a la arena.

## Bloque de estilo (se antepone a todos)

```
paper cutout illustration of {ELEMENTO}, children's picture book style, flat layered
paper shapes with soft watercolor texture and subtle paper grain, clean simple silhouette,
limited palette of deep blues, teal and one warm accent, soft rim light from above,
single subject, side view, centered, isolated on plain white background, no text,
no watermark, no frame
```

Negative: `photorealistic, 3d render, glossy, complex details, busy background,
scene, water, bubbles, text, watermark, frame, multiple subjects, cropped`

## Criaturas

| nombre archivo | {ELEMENTO} | capa | notas |
|---|---|---|---|
| `pulpo` | a friendly octopus with eight curling tentacles, warm coral-red with pale underside | agua / fondo | dos variantes: nadando (tentáculos recogidos) y posado |
| `delfin` | a playful dolphin leaping gently, grey-blue back and pale belly | agua / superficie | que mire a la izquierda, como los peces |
| `cangrejo` | a small round crab with raised claws, orange-red shell, seen from slightly above | fondo | pequeño; sombra suave bajo el cuerpo |
| `langosta` | a spiny lobster with long antennae, deep red-brown, seen from the side | fondo | antenas largas: que no se corten |
| `lenguado` | a flat flounder fish lying on sand, mottled sandy brown with both eyes on top, seen from above | fondo | muy plano; sin arena alrededor |
| `tortuga` | a sea turtle swimming with flippers spread, green-olive shell with soft pattern | agua | vista lateral-superior |
| `pez_payaso` | a small clownfish, orange with white bands | agua | peces pequeños para cardúmenes variados |
| `pez_cirujano` | a small blue tang fish with a yellow tail | agua | ídem |
| `caballito` | a seahorse with curled tail, soft yellow-orange | agua | vertical, delgado |
| `estrella` | a starfish resting on sand, warm orange, seen from above | fondo | sirve para la varita |
| `erizo` | a round sea urchin with soft spines, dark purple-blue | fondo | ídem |
| `camaron` | a small translucent shrimp, pale pink with thin legs and antennae | fondo | ídem |
| `anguila` | a moray eel peeking out of a rock hole, spotted green | fondo | opcional |
| `gaviota` | a seagull floating on the water surface, white and grey | superficie | **dudoso**: solo si queremos aves; se vería desde abajo como una silueta en la superficie |
| `roca_c`, `roca_d` | a rounded mossy rock / a cluster of small stones | fondo | variedad para la varita |
| `coral_c`, `coral_d` | a branching staghorn coral, pale orange / a round brain coral, lavender | fondo | variedad para la varita |
| `alga_b` | a tuft of sea grass, several thin green blades | fondo | variedad para la varita |

## Sonidos que harán falta (Freesound, CC0 o CC-BY)

- delfín: silbidos y clics cortos (2–3 muestras).
- pulpo / langosta / cangrejo: chasquidos y roces suaves sobre arena o piedra.
- tortuga: sin sonido propio; al acercarse, un respiro en superficie.
- lenguado / camarón / estrella / erizo: silencio o un "siseo" de arena.
- gaviota: graznido lejano, apagado como desde fuera del agua (si entra).

## Qué cambia en el código cuando existan las imágenes

1. `core/src/scene.rs`: pinceles nuevos en `Brush` y `ALL`.
2. `core/src/brush.rs`: su `BrushSpec` (instrumento, sonido natural, capa, cadencia).
3. `app/src/cards.rs`: cómo se siembra cada uno (uno por toque, en hilera, en grupo) y
   su movimiento (nadar, reposar, arrastrarse).
4. `app/src/ui.rs`: su icono en el selector de criaturas.
5. Varita mágica: pincel que al pasar siembra, al azar ponderado por capa, entre
   plantas/corales/rocas en el fondo y fauna pequeña.
