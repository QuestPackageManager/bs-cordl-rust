use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Utils+ValueContainer_1")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Utils", "ValueContainer`1", feature = "Meta+XR+ImmersiveDebugger+Utils+ValueContainer_1")]
    class ValueContainer_1<T>: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub Values: __il::Gc<__il::Il2CppArray<crate::Meta::XR::ImmersiveDebugger::Utils::ValueStruct_1<T>>>,
        }
        methods {
            inst fn GetValue(valueName: __il::Gc<__il::Il2CppString>) -> T;
            static fn Load(assetName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Meta::XR::ImmersiveDebugger::Utils::ValueContainer_1<T>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Item(valueName: __il::Gc<__il::Il2CppString>) -> T;
            static fn get_Path() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
