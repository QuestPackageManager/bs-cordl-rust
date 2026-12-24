use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongTimeFixedUpdateController")]
cordl_type! {
    #[il2cpp("", "SongTimeFixedUpdateController", feature = "SongTimeFixedUpdateController")]
    class SongTimeFixedUpdateController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub songControllerFixedTimeDidUpdateEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub songControllerTimeDidUpdateEvent: __il::Gc<crate::System::Action>,
            pub _accumulator: f32,
            pub _interpolationFactor: f32,
        }
        consts {
            kFixedDeltaTime: f32 = 0.016666668f32;
        }
        methods {
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_songControllerFixedTimeDidUpdateEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn add_songControllerTimeDidUpdateEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_fixedDeltaTime() -> f32;
            inst fn get_interpolationFactor() -> f32;
            inst fn remove_songControllerFixedTimeDidUpdateEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn remove_songControllerTimeDidUpdateEvent(value: __il::Gc<crate::System::Action>);
        }
    }
}
