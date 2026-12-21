use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+JsonUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "JsonUtility", feature = "UnityEngine+JsonUtility")]
    class JsonUtility: __il::Il2CppObject {
        methods {
            static fn FromJsonInternal(json: __il::Gc<__il::Il2CppString>, objectToOverwrite: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn FromJsonInternal_Injected(json: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, objectToOverwrite: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn FromJsonOverwrite(json: __il::Gc<__il::Il2CppString>, objectToOverwrite: __il::Gc<__il::Il2CppObject>);
            static fn FromJson_Il2CppString0<T>(json: __il::Gc<__il::Il2CppString>) -> T = "FromJson";
            static fn FromJson_Type1(json: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "FromJson";
            static fn ToJsonInternal(obj: __il::Gc<__il::Il2CppObject>, prettyPrint: bool) -> __il::Gc<__il::Il2CppString>;
            static fn ToJsonInternal_Injected(obj: __il::Gc<__il::Il2CppObject>, prettyPrint: bool, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn ToJson_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "ToJson";
            static fn ToJson__cordl_bool1(obj: __il::Gc<__il::Il2CppObject>, prettyPrint: bool) -> __il::Gc<__il::Il2CppString> = "ToJson";
        }
    }
}
