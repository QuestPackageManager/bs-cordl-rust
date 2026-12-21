use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Attr+ImageAttrib")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Attr", "ImageAttrib", feature = "Org+BouncyCastle+Bcpg+Attr+ImageAttrib")]
    class ImageAttrib: crate::Org::BouncyCastle::Bcpg::UserAttributeSubpacket {
        fields {
            pub hdrLength: i32,
            pub _version: i32,
            pub _encoding: i32,
            pub imageData: __il::Gc<__il::Il2CppArray<u8>>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Bcpg+Attr+ImageAttrib+Format")]
            pub Format = crate::Org::BouncyCastle::Bcpg::Attr::ImageAttrib_Format;
        }
        methods {
            virtual(9) fn GetImageData() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_ImageAttrib_Format_Il2CppArray2(imageType: crate::Org::BouncyCastle::Bcpg::Attr::ImageAttrib_Format, imageData: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New__cordl_bool_Il2CppArray1(forceLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>);
            static fn ToByteArray(imageType: crate::Org::BouncyCastle::Bcpg::Attr::ImageAttrib_Format, imageData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_ImageAttrib_Format_Il2CppArray2(imageType: crate::Org::BouncyCastle::Bcpg::Attr::ImageAttrib_Format, imageData: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppArray1(forceLongLength: bool, data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            virtual(8) fn get_Encoding() -> i32;
            virtual(7) fn get_Version() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+Attr+ImageAttrib+Format")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.Attr", "ImageAttrib/Format")]
    enum ImageAttrib_Format: u8 {
        Jpeg = 1u8,
    }
}
