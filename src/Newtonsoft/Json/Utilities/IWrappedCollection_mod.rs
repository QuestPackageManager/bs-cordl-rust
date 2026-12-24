use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+IWrappedCollection")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "IWrappedCollection", feature = "Newtonsoft+Json+Utilities+IWrappedCollection")]
    interface IWrappedCollection, contract = IWrappedCollection_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        methods {
            virtual(0) fn get_UnderlyingCollection() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
