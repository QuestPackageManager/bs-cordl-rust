use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DeterminismConfig")]
cordl_type! {
    #[il2cpp("", "DeterminismConfig", feature = "DeterminismConfig")]
    class DeterminismConfig: __il::Il2CppObject {
        fields {
            pub _isDeterministic_k__BackingField: bool,
            pub determinismSetEvent: __il::Gc<crate::System::Action_1<bool>>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _lastRandomSeed: u32,
        }
        methods {
            ctor fn New(initialDeterminism: bool, timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>);
            inst fn NextRandomSeed() -> u32;
            inst fn SetDeterminism(isDeterministic: bool);
            inst fn _ctor(initialDeterminism: bool, timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>) = ".ctor";
            inst fn add_determinismSetEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn get_isDeterministic() -> bool;
            inst fn remove_determinismSetEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn set_isDeterministic(value: bool);
        }
    }
}
