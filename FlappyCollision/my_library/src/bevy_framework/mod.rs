mod bevy_animation;
pub use bevy_animation::*;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::state::state::FreelyMutableState;
use bevy_egui::{
  EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext,
};

mod game_menus;
mod bevy_physics;
pub use bevy_physics::*;
mod bevy_collision;
pub use bevy_collision::*;

pub struct GameStatePlugin<T> {
  menu_state: T,
  game_start_state: T,
  game_end_state: T,
}

impl<T> GameStatePlugin<T>
  where
      T: States+FromWorld+FreelyMutableState+Default,
{
  #[allow(clippy::new_without_default)]
  pub fn new(menu_state: T, game_start_state: T, game_end_state: T) -> Self {
    Self { menu_state, game_start_state, game_end_state } //<callout id="generic_state.assign_playing" />
  }
}

//START: build
impl<T> Plugin for GameStatePlugin<T>
  where
      T: States+Copy+FromWorld+FreelyMutableState+Default,
{
  //START: run_loader
  fn build(&self, app: &mut App) {
    app.init_state::<T>();
    //START_HIGHLIGHT
    app.add_plugins(EguiPlugin::default());
    app.insert_resource(EguiGlobalSettings {
      auto_create_primary_context: false,
      ..default()
    });
    app.add_systems(Startup, setup_ui_cameras);
    //END_HIGHLIGHT
    let start = MenuResource {
      menu_state: self.menu_state,
      game_start_state: self.game_start_state,
      game_end_state: self.game_end_state,
    };
    app.insert_resource(start);
    //END: run_loader

    app.add_systems(OnEnter(self.menu_state), game_menus::setup::<T>);
    app.add_systems(Update, game_menus::run::<T>.run_if(in_state(self.menu_state)));
    app.add_systems(OnExit(self.menu_state), cleanup::<game_menus::MenuElement>);

    app.add_systems(OnEnter(self.game_end_state), game_menus::setup::<T>);
    app.add_systems(Update, game_menus::run::<T>.run_if(in_state(self.game_end_state)));
    app.add_systems(OnExit(self.game_end_state), cleanup::<game_menus::MenuElement>);

    app.add_systems(OnEnter(T::default()), crate::bevy_assets::setup);
    app.add_systems(EguiPrimaryContextPass, crate::bevy_assets::run::<T>.run_if(in_state(T::default())));
    app.add_systems(OnExit(T::default()), crate::bevy_assets::exit);
  }
}
//END: build

/// Owns the egui context for the whole program. bevy_egui attaches its UI to a
/// camera, and phase cameras are despawned on every phase change, so the UI
/// needs cameras of its own that are never despawned.
fn setup_ui_cameras(mut commands: Commands) {
  // Clears the window in phases that have no camera of their own
  commands.spawn((
    Camera2d,
    Camera { order: -100, ..default() },
    RenderLayers::none(),
  ));
  // Draws the UI on top of everything else
  commands.spawn((
    Camera2d,
    Camera {
      order: 100,
      clear_color: ClearColorConfig::None,
      ..default()
    },
    RenderLayers::none(),
    PrimaryEguiContext,
  ));
}

//START: menu_resource
#[derive(Resource)]
pub(crate) struct MenuResource<T> {
  pub(crate) menu_state: T,
  pub(crate) game_start_state: T,
  pub(crate) game_end_state: T,
}
//END: menu_resource

pub fn cleanup<T>(query: Query<Entity, With<T>>, mut commands: Commands)
  where
      T: Component,
{
  query.iter().for_each(|entity| commands.entity(entity).despawn())
}

//START: macro_set
#[macro_export]
macro_rules! add_phase {
  (
    $app:expr, $type:ty, $phase:expr,
    start => [ $($start:expr),* ],
    run => [ $($run:expr),* ],
    exit => [ $($exit:expr),* ]
  ) => {
    $($app.add_systems(
      bevy::prelude::OnEnter::<$type>($phase),
      $start
    ))*;
    $($app.add_systems(
      bevy::prelude::Update, $run.run_if(in_state($phase))
    );)*
    $($app.add_systems(
      bevy::prelude::OnExit::<$type>($phase),
      $exit
    );)*

  };
}
//END: macro_set