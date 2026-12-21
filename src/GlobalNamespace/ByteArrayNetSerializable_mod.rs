use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ByteArrayNetSerializable")]
cordl_type! {
    #[il2cpp("", "ByteArrayNetSerializable", feature = "ByteArrayNetSerializable")]
    class ByteArrayNetSerializable: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::Utils::INetSerializable,
        }
        fields {
            pub _data: __il::Gc<__il::Il2CppArray<u8>>,
            pub _length: i32,
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _allowEmpty: bool,
            pub _minLength: i32,
            pub _maxLength: i32,
        }
        methods {
            inst fn Clear();
            inst fn CopyTo_ByRefMut1(destination: __il::Gc<__il::Il2CppArray<u8>>, length: __il::ByRefMut<i32>) = "CopyTo";
            inst fn CopyTo_Il2CppArray0(destination: __il::Gc<__il::Il2CppArray<u8>>) = "CopyTo";
            inst fn Deserialize(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>);
            inst fn GetData(emptyAsNull: bool) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New__cordl_bool1(name: __il::Gc<__il::Il2CppString>, _cordl_size: i32, allowEmpty: bool);
            ctor fn New_i32__cordl_bool0(name: __il::Gc<__il::Il2CppString>, minLength: i32, maxLength: i32, allowEmpty: bool);
            inst fn Resize(length: i32);
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn SetData_Il2CppArray0(value: __il::Gc<__il::Il2CppArray<u8>>) = "SetData";
            inst fn SetData_i32_i32_1(value: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = "SetData";
            inst fn _ctor__cordl_bool1(name: __il::Gc<__il::Il2CppString>, _cordl_size: i32, allowEmpty: bool) = ".ctor";
            inst fn _ctor_i32__cordl_bool0(name: __il::Gc<__il::Il2CppString>, minLength: i32, maxLength: i32, allowEmpty: bool) = ".ctor";
            inst fn get_data() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_length() -> i32;
            static fn op_Implicit(byteArrayNetSerializable: __il::Gc<crate::GlobalNamespace::ByteArrayNetSerializable>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn set_data(value: __il::Gc<__il::Il2CppArray<u8>>);
        }
    }
}
