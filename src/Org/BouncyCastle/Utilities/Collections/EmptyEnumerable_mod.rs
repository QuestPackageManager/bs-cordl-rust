use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+EmptyEnumerable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "EmptyEnumerable", feature = "Org+BouncyCastle+Utilities+Collections+EmptyEnumerable")]
    class EmptyEnumerable: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerable,
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
