use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxGroup")]
cordl_type! {
    #[il2cpp("", "FloatFxGroup", feature = "FloatFxGroup")]
    class FloatFxGroup: crate::GlobalNamespace::LightGroupSubsystem, marker = UnityObject {
        fields {
            pub _isTriggerOnly: bool,
            pub _targets: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::FloatFxGroupEffectTarget>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_isTriggerOnly() -> bool;
            inst fn get_targets() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::FloatFxGroupEffectTarget>>>;
        }
    }
}
