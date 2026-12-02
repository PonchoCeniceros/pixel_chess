# Pixel Chess

Un juego de ajedrez 2D desarrollado en **Rust** utilizando **Bevy**.

El proyecto tiene como objetivo servir como práctica para aprender desarrollo de videojuegos con Rust y, al mismo tiempo y explorar la arquitectura **ECS (Entity Component System)** de Bevy.

## Tecnologías

- **Rust**
- **Bevy 0.19**
- Pixel Art
- ECS (Entity Component System)

## Objetivo

Construir progresivamente un juego de ajedrez funcional:

- Tablero y piezas en pixel art.
- Selección de piezas mediante mouse.
- Movimiento de piezas.
- Validación de movimientos.
- Capturas.
- Turnos.
- Jaque y jaque mate.
- Promoción de peones.
- Enroque.
- Interfaces y feedback visual.

El proyecto se desarrolla de forma incremental, implementando primero las bases del juego y posteriormente las reglas completas del ajedrez.

## Arquitectura

Por ahora el proyecto utiliza una separación sencilla en tres capas:

```text
src/
├── domain.rs
├── application.rs
├── infrastructure.rs
└── main.rs
```

## Referencias

[docs.rs/bevy](https://docs.rs/bevy/latest/bevy/?search=)

## Diagramas

1. desglose de los imports de Bevy:

```rust
mod application;
mod domain;
mod infrastructure;

// Bevy Prelude:
// `bevy::prelude::*` nos da acceso a los tipos más usados de Bevy.
//
// App             → construye y configura la aplicación Bevy.
// DefaultPlugins  → conjunto de plugins básicos de Bevy.
// Startup/Update  → horarios (schedules) donde ejecutamos nuestros sistemas.
// Commands        → solicita cambios estructurales al ECS.
// Query           → busca entidades que tengan determinados Components.
// Res<T>          → acceso de solo lectura a un Resource.
// Component       → marca un struct como Component de ECS.
// Entity          → identificador de una entidad.
//
// Renderizado:
// Sprite          → indica qué imagen/sprite dibujar.
// Transform       → posición, rotación y escala.
// Vec2/Vec3       → vectores 2D/3D.
// Camera/Camera2d  → cámara del juego.
// GlobalTransform  → transformación global.
//
// Assets:
// AssetServer     → carga assets desde `assets/`.
// Handle<T>       → referencia a un asset.
// Image           → asset de imagen.
// ImagePlugin     → configuración de imágenes.
//
// Input:
// ButtonInput<T>  → estado de botones.
// MouseButton     → botones del mouse.
//
// ECS:
// With<T>         → entidades que tienen T.
// Without<T>      → entidades que NO tienen T.
//
// Otros:
// PluginGroup     → permite configurar grupos de plugins.
// default()       → construye valores usando Default.

```

2. Diagrama de flujo para seleccionar una pieza del tablero:

```
            JUGADOR
               │
             CLICK
               │
               ▼
     ┌──────────────────┐
     │ Sistema selección│
     └────────┬─────────┘
              │
       ¿hay Selected?
         /          \
       NO            SÍ
       │             │
       ▼             ▼
seleccionar      ¿pieza propia
   pieza          en click?
                 /        \
               SÍ          NO
               │            │
               ▼            ▼
        cambiar selección  destino
                             │
                             ▼
                  obtener estado ECS
                             │
                             ▼
                     reglas del Domain
                             │
                       ¿es válido?
                       /       \
                     NO         SÍ
                     │           │
                     ▼           ▼
                 rechazar    mover pieza
                                 │
                                 ▼
                            cambiar turno
```
