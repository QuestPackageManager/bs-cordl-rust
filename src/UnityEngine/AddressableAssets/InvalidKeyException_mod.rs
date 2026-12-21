use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+InvalidKeyException")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "InvalidKeyException", feature = "UnityEngine+AddressableAssets+InvalidKeyException")]
    class InvalidKeyException: crate::System::Exception {
        fields {
            pub _Key_k__BackingField: __il::Gc<__il::Il2CppObject>,
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
            pub _MergeMode_k__BackingField: crate::System::Nullable_1<crate::UnityEngine::AddressableAssets::Addressables_MergeMode>,
            pub m_Addressables: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>,
        }
        consts {
            BaseInvalidKeyMessageFormat: &'static str = "{0}, Key={1}, Type={2}";
            IntersectionAvailableMessageFormat: &'static str = "\\nAn Intersection exists for Type={0}";
            KeyAvailableAsTypeMessageFormat: &'static str = "\\nType={0} exists for {1}";
            MergeModeBaseMessageFormat: &'static str = "{0} No {1} of Assets between {2} with Type={3}";
            MergeModeNoLocationMessageFormat: &'static str = "\\nNo Location found for Key={0}";
            MultipleTypeMismatchMessageFormat: &'static str = "{0} No Asset found for Key={1} with Type={2}. Key exists as multiple Types={3}, which is not assignable from the requested Type={2}";
            MultipleTypesMessageFormat: &'static str = "{0} Enumerable key contains multiple Types. {1}, all Keys are expected to be strings";
            NoLocationMessageFormat: &'static str = "{0} No Location found for Key={1}";
            NoMergeModeMessageFormat: &'static str = "{0} No MergeMode is set to merge the multiple keys requested. {1}, Type={2}";
            TypeMismatchMessageFormat: &'static str = "{0} No Asset found for Key={1} with Type={2}. Key exists as Type={3}, which is not assignable from the requested Type={2}";
            UnionAvailableForKeysMessageFormat: &'static str = "\\nUnion of Type={0} found with {1}";
            UnionAvailableForKeysWithoutOtherMessageFormat: &'static str = "\\nUnion of Type={0} found with {1}. Without {2}";
        }
        types {
            #[cfg(feature = "UnityEngine+AddressableAssets+InvalidKeyException+Format")]
            pub Format = crate::UnityEngine::AddressableAssets::InvalidKeyException_Format;
        }
        methods {
            inst fn FormatMergeModeMessage(format: crate::UnityEngine::AddressableAssets::InvalidKeyException_Format, keysAvailable: __il::Gc<__il::Il2CppString>, keysUnavailable: __il::Gc<__il::Il2CppString>, typeString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn FormatMessage(format: crate::UnityEngine::AddressableAssets::InvalidKeyException_Format, foundWithTypeString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn FormatMultipleAssignableTypesMessage(keyString: __il::Gc<__il::Il2CppString>, typesAvailableForKey: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Type>>>) -> __il::Gc<__il::Il2CppString>;
            inst fn FormatNotFoundMessage(keyString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn FormatTypeNotAssignableMessage(keyString: __il::Gc<__il::Il2CppString>, typesAvailableForKey: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Type>>>) -> __il::Gc<__il::Il2CppString>;
            static fn GetCSVString(enumerator: __il::Gc<crate::System::Collections::IEnumerable>, prefixSingle: __il::Gc<__il::Il2CppString>, prefixPlural: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetKeyString() -> __il::Gc<__il::Il2CppString>;
            inst fn GetMessageForSingleKey(keyString: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetMessageforMergeKeys(keys: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetTypeToKeys(key: __il::Gc<__il::Il2CppString>, typeToKeys: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>>>) -> bool;
            inst fn GetTypesForKey(keyString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::System::Type>>>;
            ctor fn New_5();
            ctor fn New_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>);
            ctor fn New_Il2CppObject_Type1(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>);
            ctor fn New_Il2CppObject_Type_AddressablesImpl2(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, addr: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>);
            ctor fn New_Il2CppObject_Type_Addressables_MergeMode3(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, mergeMode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode);
            ctor fn New_Il2CppObject_Type_Addressables_MergeMode_AddressablesImpl4(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, mergeMode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode, addr: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>);
            ctor fn New_Il2CppString6(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception7(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext8(message: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_5() = ".ctor";
            inst fn _ctor_Il2CppObject0(key: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppObject_Type1(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn _ctor_Il2CppObject_Type_AddressablesImpl2(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, addr: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>) = ".ctor";
            inst fn _ctor_Il2CppObject_Type_Addressables_MergeMode3(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, mergeMode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode) = ".ctor";
            inst fn _ctor_Il2CppObject_Type_Addressables_MergeMode_AddressablesImpl4(key: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, mergeMode: crate::UnityEngine::AddressableAssets::Addressables_MergeMode, addr: __il::Gc<crate::UnityEngine::AddressableAssets::AddressablesImpl>) = ".ctor";
            inst fn _ctor_Il2CppString6(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception7(message: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext8(message: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_MergeMode() -> crate::System::Nullable_1<crate::UnityEngine::AddressableAssets::Addressables_MergeMode>;
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
            inst fn set_Key(value: __il::Gc<__il::Il2CppObject>);
            inst fn set_Type(value: __il::Gc<crate::System::Type>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AddressableAssets+InvalidKeyException+Format")]
cordl_type! {
    #[il2cpp("UnityEngine.AddressableAssets", "InvalidKeyException/Format")]
    enum InvalidKeyException_Format: i32 {
        IntersectionAvailable = 9i32,
        KeyAvailableAsType = 10i32,
        MergeModeBase = 6i32,
        MultipleTypeMismatch = 5i32,
        MultipleTypesRequested = 2i32,
        NoLocation = 3i32,
        NoMergeMode = 1i32,
        StandardMessage = 0i32,
        TypeMismatch = 4i32,
        UnionAvailableForKeys = 7i32,
        UnionAvailableForKeysWithoutOther = 8i32,
    }
}
