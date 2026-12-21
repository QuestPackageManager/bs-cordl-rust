use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+MessageDictionary")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "MessageDictionary", feature = "System+Runtime+Remoting+Messaging+MessageDictionary")]
    class MessageDictionary: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IDictionary,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _internalProperties: __il::Gc<crate::System::Collections::IDictionary>,
            pub _message: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>,
            pub _methodKeys: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _ownProperties: bool,
        }
        types {
            #[cfg(feature = "System+Runtime+Remoting+Messaging+MessageDictionary+DictionaryEnumerator")]
            pub DictionaryEnumerator = crate::System::Runtime::Remoting::Messaging::MessageDictionary_DictionaryEnumerator;
        }
        methods {
            inst fn Add(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            virtual(20) fn AllocInternalProperties() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn Clear();
            inst fn Contains(key: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            inst fn GetInternalProperties() -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(21) fn GetMethodProperty(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn HasUserData() -> bool;
            inst fn IsOverridenKey(key: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New(message: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>);
            inst fn Remove(key: __il::Gc<__il::Il2CppObject>);
            virtual(22) fn SetMethodProperty(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(message: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMethodMessage>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_InternalDictionary() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn get_IsFixedSize() -> bool;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item(key: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Keys() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
            inst fn set_Item(key: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
            inst fn set_MethodKeys(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Remoting+Messaging+MessageDictionary+DictionaryEnumerator"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "MessageDictionary/DictionaryEnumerator", feature = "System+Runtime+Remoting+Messaging+MessageDictionary+DictionaryEnumerator")]
    class MessageDictionary_DictionaryEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _methodDictionary: __il::Gc<crate::System::Runtime::Remoting::Messaging::MessageDictionary>,
            pub _hashtableEnum: __il::Gc<crate::System::Collections::IDictionaryEnumerator>,
            pub _posMethod: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(methodDictionary: __il::Gc<crate::System::Runtime::Remoting::Messaging::MessageDictionary>);
            inst fn Reset();
            inst fn _ctor(methodDictionary: __il::Gc<crate::System::Runtime::Remoting::Messaging::MessageDictionary>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
