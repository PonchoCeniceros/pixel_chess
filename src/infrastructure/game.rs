// Bevy Prelude:
// nos da acceso a los tipos más usados de Bevy.
use bevy::prelude::*;

// Dominio del ajedrez:
// nos da acceso a los tipos definidos en `domain.rs`.
use crate::domain::*;
use crate::infrastructure::engine::Engine;

pub struct Game;

impl Game {
    ///
    /// Seleccionar una pieza del tablero
    ///
    pub fn select_piece(
        mouse: Res<ButtonInput<MouseButton>>,
        windows: Query<&Window>,
        camera: Query<(&Camera, &GlobalTransform)>,
        pieces: Query<(Entity, &ChessPiece)>,
        mut commands: Commands,
    ) {
        // si el boton del mouse no fue presionado, no vamos
        if !mouse.just_pressed(MouseButton::Left) {
            return;
        }

        let window = windows.single().unwrap();
        let (camera, camera_transform) = camera.single().unwrap();

        // ① extraer la posicion del cursor
        // ② extraer la posicion del viewport
        // ③ calcular el escaque que se selecciono
        let Some(cursor_position) = window.cursor_position() else {
            return;
        };

        let Ok(world_position) = camera.viewport_to_world_2d(camera_transform, cursor_position)
        else {
            return;
        };

        let Some(square) = Engine::world_to_square(world_position) else {
            return;
        };

        // localizar cual fue la pieza que "seleccione con el mouse" y a marcarla justamente como
        // seleccionada
        for (entity, piece) in &pieces {
            if piece.square == square {
                commands.entity(entity).insert(Selected);
                println!("Seleccioné {:?} en {:?}", piece.kind, square);
            }
        }
    }

    ///
    /// buscar y seleccionar a los reyes en el tablero
    ///
    fn _select_king(mut commands: Commands, query: Query<(Entity, &ChessPiece)>) {
        for (entity, piece) in &query {
            if piece.kind == PieceKind::King {
                commands.entity(entity).insert(Selected);
            }
        }
    }
}
