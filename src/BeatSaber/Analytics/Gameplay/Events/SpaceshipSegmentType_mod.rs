use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Gameplay+Events+SpaceshipSegmentType")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Gameplay.Events", "SpaceshipSegmentType", feature = "BeatSaber+Analytics+Gameplay+Events+SpaceshipSegmentType")]
    class SpaceshipSegmentType: __il::Il2CppObject {
        fields {
            pub _Value_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(value: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
