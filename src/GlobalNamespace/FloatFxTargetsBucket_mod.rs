use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FloatFxTargetsBucket")]
cordl_type! {
    #[il2cpp("", "FloatFxTargetsBucket", feature = "FloatFxTargetsBucket")]
    class FloatFxTargetsBucket: __il::Il2CppObject {
        fields {
            pub _targets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FloatFxGroupEffectTarget>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_targets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FloatFxGroupEffectTarget>>>;
        }
    }
}
