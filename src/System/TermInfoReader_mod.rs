use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TermInfoReader")]
cordl_type! {
    #[il2cpp("System", "TermInfoReader", feature = "System+TermInfoReader")]
    class TermInfoReader: __il::Il2CppObject {
        fields {
            pub boolSize: i32,
            pub numSize: i32,
            pub strOffsets: i32,
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub booleansOffset: i32,
            pub intOffset: i32,
        }
        methods {
            inst fn DetermineVersion(magic: i16);
            inst fn GetInt16(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> i16;
            inst fn GetString(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetStringBytes_Il2CppArray_i32_1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "GetStringBytes";
            inst fn GetStringBytes_TermInfoStrings0(tstr: crate::System::TermInfoStrings) -> __il::Gc<__il::Il2CppArray<u8>> = "GetStringBytes";
            inst fn Get_TermInfoNumbers0(number: crate::System::TermInfoNumbers) -> i32 = "Get";
            inst fn Get_TermInfoStrings1(tstr: crate::System::TermInfoStrings) -> __il::Gc<__il::Il2CppString> = "Get";
            ctor fn New_Il2CppArray1(term: __il::Gc<__il::Il2CppString>, buffer: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString0(term: __il::Gc<__il::Il2CppString>, filename: __il::Gc<__il::Il2CppString>);
            inst fn ReadHeader(buffer: __il::Gc<__il::Il2CppArray<u8>>, position: __il::ByRefMut<i32>);
            inst fn ReadNames(buffer: __il::Gc<__il::Il2CppArray<u8>>, position: __il::ByRefMut<i32>);
            inst fn _ctor_Il2CppArray1(term: __il::Gc<__il::Il2CppString>, buffer: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString0(term: __il::Gc<__il::Il2CppString>, filename: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
