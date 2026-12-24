use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Resources+IResourceReader")]
cordl_type! {
    #[il2cpp("System.Resources", "IResourceReader", feature = "System+Resources+IResourceReader")]
    interface IResourceReader, contract = IResourceReader_Methods {
        implements {
            crate::System::Collections::IEnumerable,
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn Close();
            virtual(1) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
        }
    }
}
