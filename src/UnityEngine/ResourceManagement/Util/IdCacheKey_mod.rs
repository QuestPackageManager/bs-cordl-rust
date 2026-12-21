use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+IdCacheKey")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "IdCacheKey", feature = "UnityEngine+ResourceManagement+Util+IdCacheKey")]
    class IdCacheKey: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>>,
            crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey,
        }
        fields {
            pub _cordl_ID: __il::Gc<__il::Il2CppString>,
            pub locationType: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn Equals_IOperationCacheKey2(other: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IOperationCacheKey>) -> bool = "Equals";
            inst fn Equals_IdCacheKey0(other: __il::Gc<crate::UnityEngine::ResourceManagement::Util::IdCacheKey>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_Il2CppString0(id: __il::Gc<__il::Il2CppString>);
            ctor fn New_Type_Il2CppString1(locType: __il::Gc<crate::System::Type>, id: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_Il2CppString0(id: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Type_Il2CppString1(locType: __il::Gc<crate::System::Type>, id: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
