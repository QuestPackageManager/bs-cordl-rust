use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StringSignal")]
cordl_type! {
    #[il2cpp("", "StringSignal", feature = "StringSignal")]
    class StringSignal: crate::GlobalNamespace::GenericSignal_1<__il::Gc<__il::Il2CppString>>, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
