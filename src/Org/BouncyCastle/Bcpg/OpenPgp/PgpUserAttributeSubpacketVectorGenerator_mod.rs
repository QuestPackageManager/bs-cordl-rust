use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpUserAttributeSubpacketVectorGenerator"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpUserAttributeSubpacketVectorGenerator", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpUserAttributeSubpacketVectorGenerator")]
    class PgpUserAttributeSubpacketVectorGenerator: __il::Il2CppObject {
        fields {
            pub list: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            virtual(5) fn Generate() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpUserAttributeSubpacketVector>;
            ctor fn New();
            virtual(4) fn SetImageAttribute(imageType: crate::Org::BouncyCastle::Bcpg::Attr::ImageAttrib_Format, imageData: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
