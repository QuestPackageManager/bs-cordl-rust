use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpUserAttributeSubpacketVector")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpUserAttributeSubpacketVector", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpUserAttributeSubpacketVector")]
    class PgpUserAttributeSubpacketVector: __il::Il2CppObject {
        fields {
            pub packets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacket>>>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetImageAttribute() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::Attr::ImageAttrib>;
            inst fn GetSubpacket(_cordl_type: crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacketTag) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacket>;
            ctor fn New(packets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacket>>>);
            inst fn ToSubpacketArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacket>>>;
            inst fn _ctor(packets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacket>>>) = ".ctor";
        }
    }
}
