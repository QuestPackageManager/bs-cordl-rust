use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+UserAttributeSubpacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "UserAttributeSubpacket", feature = "Org+BouncyCastle+Bcpg+UserAttributeSubpacket")]
    class UserAttributeSubpacket: __il::Il2CppObject {
        fields {
            pub _cordl_type: crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacketTag,
            pub longLength: bool,
            pub data: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(6) fn Encode(os: __il::Gc<crate::System::IO::Stream>);
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(5) fn GetData() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_Il2CppArray0(_cordl_type: crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacketTag, data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New__cordl_bool_Il2CppArray1(_cordl_type: crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacketTag, forceLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor_Il2CppArray0(_cordl_type: crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacketTag, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppArray1(_cordl_type: crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacketTag, forceLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(4) fn get_SubpacketType() -> crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacketTag;
        }
    }
}
