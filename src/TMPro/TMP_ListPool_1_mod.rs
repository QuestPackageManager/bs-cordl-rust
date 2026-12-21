use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_ListPool_1")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_ListPool`1", feature = "TMPro+TMP_ListPool_1")]
    class TMP_ListPool_1<T>: __il::Il2CppObject {
        methods {
            static fn Get() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            static fn Release(toRelease: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
        }
    }
}
