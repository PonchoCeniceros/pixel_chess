// Bevy Prelude:
// nos da acceso a los tipos más usados de Bevy.
use bevy::prelude::*;

// Dominio del ajedrez:
// nos da acceso a los tipos definidos en `domain.rs`.
use crate::domain::*;

/**
 * constanstes para el renderizado y "fisicas" del tablero
 */
pub const GAME_THEME: &str = "cburnett_theme";
pub const BOARD_SIZE: f32 = 180.0;
pub const BOARD_SCALE: f32 = 2.0;
pub const PIECE_SCALE: f32 = 0.5; // PNG de 81 px (40.5 lógicos × 2 en Retina)
pub const SQUARE_SIZE: f32 = BOARD_SIZE / 8.0;

pub struct Engine {}

impl Engine {
    ///
    /// mapear posicion en el dominio del tablero al dominio del videojuego
    ///
    pub fn square_to_world(square: Square) -> Vec3 {
        let x = -BOARD_SIZE / 2.0 + SQUARE_SIZE / 2.0 + square.file as f32 * SQUARE_SIZE;
        let y = -BOARD_SIZE / 2.0 + SQUARE_SIZE / 2.0 + square.rank as f32 * SQUARE_SIZE;
        Vec3::new(x * BOARD_SCALE, y * BOARD_SCALE, 1.0)
    }

    ///
    ///mapear posicion en el dominio del videojuego al dominio del tablero
    ///
    pub fn world_to_square(position: Vec2) -> Option<Square> {
        let board_size = BOARD_SIZE * BOARD_SCALE;
        let x = position.x + board_size / 2.0;
        let y = position.y + board_size / 2.0;

        if x < 0.0 || x >= board_size || y < 0.0 || y >= board_size {
            return None;
        }

        let file = (x / (SQUARE_SIZE * BOARD_SCALE)) as u8;
        let rank = (y / (SQUARE_SIZE * BOARD_SCALE)) as u8;
        Some(Square { file, rank })
    }

    ///
    /// renderizar una pieza en el tablero
    ///
    pub fn spawn_piece(
        commands: &mut Commands,
        asset_server: &AssetServer,
        color: PieceColor,
        kind: PieceKind,
        square: Square,
    ) {
        let color_name = match color {
            PieceColor::White => "white",
            PieceColor::Black => "black",
        };

        let piece_name = match kind {
            PieceKind::Pawn => "pawn",
            PieceKind::Knight => "knight",
            PieceKind::Bishop => "bishop",
            PieceKind::Rook => "rook",
            PieceKind::Queen => "queen",
            PieceKind::King => "king",
        };

        let path = format!("{GAME_THEME}/{color_name}_{piece_name}.png");
        let image = asset_server.load(path);

        commands.spawn((
            ChessPiece {
                color,
                kind,
                square,
            },
            Sprite { image, ..default() },
            Transform {
                translation: Self::square_to_world(square),
                scale: Vec3::splat(PIECE_SCALE),
                ..default()
            },
        ));
    }

    ///
    /// renderizar todo el juego en el tablero
    ///
    pub fn spawn_game(commands: &mut Commands, asset_server: &AssetServer) {
        // Piezas negras
        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::Black,
            PieceKind::Rook,
            Square { file: 0, rank: 7 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::Black,
            PieceKind::Knight,
            Square { file: 1, rank: 7 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::Black,
            PieceKind::Bishop,
            Square { file: 2, rank: 7 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::Black,
            PieceKind::Queen,
            Square { file: 3, rank: 7 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::Black,
            PieceKind::King,
            Square { file: 4, rank: 7 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::Black,
            PieceKind::Bishop,
            Square { file: 5, rank: 7 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::Black,
            PieceKind::Knight,
            Square { file: 6, rank: 7 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::Black,
            PieceKind::Rook,
            Square { file: 7, rank: 7 },
        );

        for file in 0..8 {
            Self::spawn_piece(
                commands,
                asset_server,
                PieceColor::Black,
                PieceKind::Pawn,
                Square { file, rank: 6 },
            );
        }

        // Piezas blancas
        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::White,
            PieceKind::Rook,
            Square { file: 0, rank: 0 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::White,
            PieceKind::Knight,
            Square { file: 1, rank: 0 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::White,
            PieceKind::Bishop,
            Square { file: 2, rank: 0 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::White,
            PieceKind::Queen,
            Square { file: 3, rank: 0 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::White,
            PieceKind::King,
            Square { file: 4, rank: 0 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::White,
            PieceKind::Bishop,
            Square { file: 5, rank: 0 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::White,
            PieceKind::Knight,
            Square { file: 6, rank: 0 },
        );

        Self::spawn_piece(
            commands,
            asset_server,
            PieceColor::White,
            PieceKind::Rook,
            Square { file: 7, rank: 0 },
        );

        for file in 0..8 {
            Self::spawn_piece(
                commands,
                asset_server,
                PieceColor::White,
                PieceKind::Pawn,
                Square { file, rank: 1 },
            );
        }
    }

    ///
    /// iniciar una partida de ajedrez
    ///
    pub fn init_game(mut commands: Commands, asset_server: Res<AssetServer>) {
        // colocar la camara
        commands.spawn(Camera2d);
        // renderizar el tablero de juego
        // casilla por casilla: a1 (0,0) es oscura
        let light = asset_server.load(format!("{GAME_THEME}/square_light.png"));
        let dark = asset_server.load(format!("{GAME_THEME}/square_dark.png"));
        for file in 0..8u8 {
            for rank in 0..8u8 {
                let image = if (file + rank) % 2 == 1 {
                    light.clone()
                } else {
                    dark.clone()
                };
                let mut translation = Engine::square_to_world(Square { file, rank });
                translation.z = 0.0;
                commands.spawn((
                    Sprite {
                        image,
                        custom_size: Some(Vec2::splat(SQUARE_SIZE * BOARD_SCALE)),
                        ..default()
                    },
                    Transform::from_translation(translation),
                ));
            }
        }
        // renderizar las piezas sobre el tablero
        Engine::spawn_game(&mut commands, &asset_server);
    }
}
