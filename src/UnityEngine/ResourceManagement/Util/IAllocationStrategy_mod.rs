use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+IAllocationStrategy")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "IAllocationStrategy", feature = "UnityEngine+ResourceManagement+Util+IAllocationStrategy")]
    interface IAllocationStrategy, contract = IAllocationStrategy_Methods {
        methods {
            virtual(1) fn Release(typeHash: i32, obj: __il::Gc<__il::Il2CppObject>);
            virtual(0) fn _New(_cordl_type: __il::Gc<crate::System::Type>, typeHash: i32) -> __il::Gc<__il::Il2CppObject> = "New";
        }
    }
}
