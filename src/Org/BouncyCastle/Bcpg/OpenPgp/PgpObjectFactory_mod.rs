use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpObjectFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpObjectFactory", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpObjectFactory")]
    class PgpObjectFactory: __il::Il2CppObject {
        fields {
            pub bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>,
        }
        methods {
            inst fn AllPgpObjects() -> __il::Gc<crate::System::Collections::IList>;
            inst fn FilterPgpObjects(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::IList>;
            ctor fn New_Il2CppArray1(bytes: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Stream0(inputStream: __il::Gc<crate::System::IO::Stream>);
            inst fn NextObject() -> __il::Gc<__il::Il2CppObject>;
            inst fn NextPgpObject() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpObject>;
            inst fn _ctor_Il2CppArray1(bytes: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Stream0(inputStream: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
