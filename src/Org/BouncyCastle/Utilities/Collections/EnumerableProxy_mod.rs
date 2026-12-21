use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Collections+EnumerableProxy")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Collections", "EnumerableProxy", feature = "Org+BouncyCastle+Utilities+Collections+EnumerableProxy")]
    class EnumerableProxy: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub inner: __il::Gc<crate::System::Collections::IEnumerable>,
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New(inner: __il::Gc<crate::System::Collections::IEnumerable>);
            inst fn _ctor(inner: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
        }
    }
}
