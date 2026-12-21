use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IEnumerableExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IEnumerableExtensions", feature = "UnityEngine+UIElements+IEnumerableExtensions")]
    class IEnumerableExtensions: __il::Il2CppObject {
        methods {
            static fn GetCount(collection: __il::Gc<crate::System::Collections::IEnumerable>) -> i32;
        }
    }
}
