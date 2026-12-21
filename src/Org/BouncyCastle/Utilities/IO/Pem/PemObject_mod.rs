use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+IO+Pem+PemObject")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.IO.Pem", "PemObject", feature = "Org+BouncyCastle+Utilities+IO+Pem+PemObject")]
    class PemObject: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Utilities::IO::Pem::PemObjectGenerator,
        }
        fields {
            pub _cordl_type: __il::Gc<__il::Il2CppString>,
            pub headers: __il::Gc<crate::System::Collections::IList>,
            pub content: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Generate() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>;
            ctor fn New_IList_Il2CppArray1(_cordl_type: __il::Gc<__il::Il2CppString>, headers: __il::Gc<crate::System::Collections::IList>, content: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray0(_cordl_type: __il::Gc<__il::Il2CppString>, content: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_IList_Il2CppArray1(_cordl_type: __il::Gc<__il::Il2CppString>, headers: __il::Gc<crate::System::Collections::IList>, content: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray0(_cordl_type: __il::Gc<__il::Il2CppString>, content: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Content() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_Headers() -> __il::Gc<crate::System::Collections::IList>;
            inst fn get_Type() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
