use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IEnumerableExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IEnumerableExtensions", feature = "UnityEngine+UIElements+IEnumerableExtensions")]
    class IEnumerableExtensions: __il::Il2CppObject {
        methods {
            static fn HasValues(collection: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> bool;
        }
    }
}
