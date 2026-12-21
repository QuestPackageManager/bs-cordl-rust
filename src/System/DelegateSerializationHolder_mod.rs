use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+DelegateSerializationHolder")]
cordl_type! {
    #[il2cpp("System", "DelegateSerializationHolder", feature = "System+DelegateSerializationHolder")]
    class DelegateSerializationHolder: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Serialization::IObjectReference,
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _delegate: __il::Gc<crate::System::Delegate>,
        }
        types {
            #[cfg(feature = "System+DelegateSerializationHolder+DelegateEntry")]
            pub DelegateEntry = crate::System::DelegateSerializationHolder_DelegateEntry;
        }
        methods {
            static fn GetDelegateData(instance: __il::Gc<crate::System::Delegate>, info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn GetRealObject(context: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, ctx: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, ctx: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+DelegateSerializationHolder+DelegateEntry")]
cordl_type! {
    #[il2cpp("System", "DelegateSerializationHolder/DelegateEntry", feature = "System+DelegateSerializationHolder+DelegateEntry")]
    class DelegateSerializationHolder_DelegateEntry: __il::Il2CppObject {
        fields {
            pub _cordl_type: __il::Gc<__il::Il2CppString>,
            pub assembly: __il::Gc<__il::Il2CppString>,
            pub target: __il::Gc<__il::Il2CppObject>,
            pub targetTypeAssembly: __il::Gc<__il::Il2CppString>,
            pub targetTypeName: __il::Gc<__il::Il2CppString>,
            pub methodName: __il::Gc<__il::Il2CppString>,
            pub delegateEntry: __il::Gc<crate::System::DelegateSerializationHolder_DelegateEntry>,
        }
        methods {
            inst fn DeserializeDelegate(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, index: i32) -> __il::Gc<crate::System::Delegate>;
            ctor fn New(del: __il::Gc<crate::System::Delegate>, targetLabel: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(del: __il::Gc<crate::System::Delegate>, targetLabel: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
