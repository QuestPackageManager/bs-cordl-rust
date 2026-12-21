use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Bindings+VisibleToOtherModulesAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Bindings", "VisibleToOtherModulesAttribute", feature = "UnityEngine+Bindings+VisibleToOtherModulesAttribute")]
    class VisibleToOtherModulesAttribute: crate::System::Attribute {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppArray1(modules: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppArray1(modules: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
