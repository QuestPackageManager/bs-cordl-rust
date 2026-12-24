use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+ILSupport")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "ILSupport", feature = "Unity+Collections+LowLevel+Unsafe+ILSupport")]
    class ILSupport: __il::Il2CppObject {
        methods {
            static fn AddressOf<T>(thing: __il::ByRef<T>) -> __il::Gc<__il::Il2CppObject>;
            static fn AsRef<T>(thing: __il::ByRef<T>) -> T as __il::ByRefMut<T>;
        }
    }
}
