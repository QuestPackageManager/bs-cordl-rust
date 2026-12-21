use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+SegmentState")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay", "SegmentState", feature = "BeatSaber+Analytics+Gameplay+SegmentState")]
    class SegmentState: __il::Il2CppObject {
        fields {
            pub Type: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentType>,
            pub Settings: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentEventSettingsField>,
            pub SeqNum: i32,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentType>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::BeatSaber::Analytics::Gameplay::Events::SpaceshipSegmentType>) = ".ctor";
        }
    }
}
