use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UnitySerializationHolder")]
cordl_type! {
    #[il2cpp("System", "UnitySerializationHolder", feature = "System+UnitySerializationHolder")]
    class UnitySerializationHolder: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::IObjectReference,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub m_instantiation: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub m_elementTypes: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_genericParameterPosition: i32,
            pub m_declaringType: __il::Gc<crate::System::Type>,
            pub m_declaringMethod: __il::Gc<crate::System::Reflection::MethodBase>,
            pub m_data: __il::Gc<__il::Il2CppString>,
            pub m_assemblyName: __il::Gc<__il::Il2CppString>,
            pub m_unityType: i32,
        }
        methods {
            static fn AddElementTypes(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, _cordl_type: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<crate::System::RuntimeType>;
            virtual(6) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            virtual(7) fn GetRealObject(context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppObject>;
            static fn GetUnitySerializationInfo_RuntimeType1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, _cordl_type: __il::Gc<crate::System::RuntimeType>) = "GetUnitySerializationInfo";
            static fn GetUnitySerializationInfo_i32_0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, unityType: i32) = "GetUnitySerializationInfo";
            static fn GetUnitySerializationInfo_i32_Il2CppString_RuntimeAssembly2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, unityType: i32, data: __il::Gc<__il::Il2CppString>, assembly: __il::Gc<crate::System::Reflection::RuntimeAssembly>) = "GetUnitySerializationInfo";
            inst fn MakeElementTypes(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            ctor fn New(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn ThrowInsufficientInformation(field: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
