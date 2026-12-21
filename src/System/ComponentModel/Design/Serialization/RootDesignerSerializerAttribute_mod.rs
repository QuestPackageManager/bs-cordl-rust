use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+ComponentModel+Design+Serialization+RootDesignerSerializerAttribute"
)]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design.Serialization", "RootDesignerSerializerAttribute", feature = "System+ComponentModel+Design+Serialization+RootDesignerSerializerAttribute")]
    class RootDesignerSerializerAttribute: crate::System::Attribute {
        fields {
            pub _typeId: __il::Gc<__il::Il2CppString>,
            pub _Reloadable_k__BackingField: bool,
            pub _SerializerTypeName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _SerializerBaseTypeName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(serializerTypeName: __il::Gc<__il::Il2CppString>, baseSerializerTypeName: __il::Gc<__il::Il2CppString>, reloadable: bool);
            inst fn _ctor(serializerTypeName: __il::Gc<__il::Il2CppString>, baseSerializerTypeName: __il::Gc<__il::Il2CppString>, reloadable: bool) = ".ctor";
            inst fn get_SerializerBaseTypeName() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn get_TypeId() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
