use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+RandomNumberGenerator")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "RandomNumberGenerator", feature = "System+Security+Cryptography+RandomNumberGenerator")]
    class RandomNumberGenerator: __il::Il2CppObject, contract = RandomNumberGenerator_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            static fn Create() -> __il::Gc<crate::System::Security::Cryptography::RandomNumberGenerator>;
            inst fn Dispose_0() = "Dispose";
            virtual(5) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            abstract(6) fn GetBytes(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
