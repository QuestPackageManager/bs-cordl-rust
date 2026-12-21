use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SerializationEvents")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SerializationEvents", feature = "System+Runtime+Serialization+SerializationEvents")]
    class SerializationEvents: __il::Il2CppObject {
        fields {
            pub _onSerializingMethods: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Reflection::MethodInfo>>>,
            pub _onSerializedMethods: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Reflection::MethodInfo>>>,
            pub _onDeserializingMethods: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Reflection::MethodInfo>>>,
            pub _onDeserializedMethods: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Reflection::MethodInfo>>>,
        }
        methods {
            static fn AddOnDelegate(obj: __il::Gc<__il::Il2CppObject>, handler: __il::Gc<crate::System::Runtime::Serialization::SerializationEventHandler>, methods: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Reflection::MethodInfo>>>) -> __il::Gc<crate::System::Runtime::Serialization::SerializationEventHandler>;
            inst fn AddOnDeserialized(obj: __il::Gc<__il::Il2CppObject>, handler: __il::Gc<crate::System::Runtime::Serialization::SerializationEventHandler>) -> __il::Gc<crate::System::Runtime::Serialization::SerializationEventHandler>;
            inst fn AddOnSerialized(obj: __il::Gc<__il::Il2CppObject>, handler: __il::Gc<crate::System::Runtime::Serialization::SerializationEventHandler>) -> __il::Gc<crate::System::Runtime::Serialization::SerializationEventHandler>;
            inst fn GetMethodsWithAttribute(attribute: __il::Gc<crate::System::Type>, t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Reflection::MethodInfo>>>;
            static fn InvokeOnDelegate(obj: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext, methods: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Reflection::MethodInfo>>>);
            inst fn InvokeOnDeserialized(obj: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn InvokeOnDeserializing(obj: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn InvokeOnSerializing(obj: __il::Gc<__il::Il2CppObject>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New(t: __il::Gc<crate::System::Type>);
            inst fn _ctor(t: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_HasOnSerializingEvents() -> bool;
        }
    }
}
