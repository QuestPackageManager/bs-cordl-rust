use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+DefaultAllocationStrategy")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "DefaultAllocationStrategy", feature = "UnityEngine+ResourceManagement+Util+DefaultAllocationStrategy")]
    class DefaultAllocationStrategy: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ResourceManagement::Util::IAllocationStrategy,
        }
        methods {
            ctor fn New();
            inst fn Release(typeHash: i32, obj: __il::Gc<__il::Il2CppObject>);
            inst fn _New(_cordl_type: __il::Gc<crate::System::Type>, typeHash: i32) -> __il::Gc<__il::Il2CppObject> = "New";
            inst fn _ctor() = ".ctor";
        }
    }
}
