use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+EmptyEnumerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "EmptyEnumerator", feature = "Org+BouncyCastle+Utilities+Collections+EmptyEnumerator")]
    class EmptyEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
