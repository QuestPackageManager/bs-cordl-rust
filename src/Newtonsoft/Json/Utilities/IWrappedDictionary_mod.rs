use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+IWrappedDictionary")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "IWrappedDictionary", feature = "Newtonsoft+Json+Utilities+IWrappedDictionary")]
    interface IWrappedDictionary, contract = IWrappedDictionary_Methods {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
        }
        methods {
            virtual(0) fn get_UnderlyingDictionary() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
