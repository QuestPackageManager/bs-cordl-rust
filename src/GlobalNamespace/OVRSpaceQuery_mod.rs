use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRSpaceQuery")]
cordl_type! {
    #[il2cpp("", "OVRSpaceQuery", feature = "OVRSpaceQuery")]
    class OVRSpaceQuery: __il::Il2CppObject {
        consts {
            DefaultStorageLocation: crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation = <crate::GlobalNamespace::OVRPlugin_SpaceStorageLocation>::Cloud;
            DefaultTimeout: f64 = 0f64;
            MaxResultsForAnchors: i32 = 1024i32;
            MaxResultsForGroup: i32 = 1024i32;
        }
        types {
            #[cfg(feature = "OVRSpaceQuery+Options")]
            pub Options = crate::GlobalNamespace::OVRSpaceQuery_Options;
            #[cfg(feature = "OVRSpaceQuery+QueryInfoUnion")]
            pub QueryInfoUnion = crate::GlobalNamespace::OVRSpaceQuery_QueryInfoUnion;
        }
        methods {
            static fn AppendAnchors(query: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2>, anchorIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>) -> crate::System::ValueTuple_2<crate::GlobalNamespace::OVRPlugin_Result, __il::Gc<__il::Il2CppString>>;
            static fn ForAnchors(anchorIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>, query: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2>) -> crate::System::ValueTuple_2<crate::GlobalNamespace::OVRPlugin_Result, __il::Gc<__il::Il2CppString>>;
            static fn ForAnchorsThrow(anchorIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>, argName: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2;
            static fn ForAnchorsUnchecked(anchorIds: crate::GlobalNamespace::OVREnumerable_1<crate::System::Guid>) -> crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2;
            static fn ForComponent(_cordl_type: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, query: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2>) -> crate::System::ValueTuple_2<crate::GlobalNamespace::OVRPlugin_Result, __il::Gc<__il::Il2CppString>>;
            static fn ForComponentThrow(_cordl_type: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, argName: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2;
            static fn ForComponentUnchecked(_cordl_type: crate::GlobalNamespace::OVRPlugin_SpaceComponentType) -> crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2;
            static fn ForGroup(groupUuid: crate::System::Guid, query: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2>, anchorIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>) -> crate::System::ValueTuple_2<crate::GlobalNamespace::OVRPlugin_Result, __il::Gc<__il::Il2CppString>>;
            static fn ForGroupThrow(groupUuid: crate::System::Guid, argName: __il::Gc<__il::Il2CppString>, anchorIds: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>) -> crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2;
            static fn ForGroupUnchecked(groupUuid: crate::System::Guid, anchorIds: crate::GlobalNamespace::OVREnumerable_1<crate::System::Guid>) -> crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2;
            static fn PostProcessQuery(query: __il::ByRefMut<crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2>, result: crate::GlobalNamespace::OVRPlugin_Result, why: __il::ByRef<__il::Gc<__il::Il2CppString>>) -> crate::System::ValueTuple_2<crate::GlobalNamespace::OVRPlugin_Result, __il::Gc<__il::Il2CppString>>;
            static fn ToV1(query2: __il::ByRef<crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2>) -> crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo;
            static fn ToV2(query1: __il::ByRef<crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo>) -> crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2;
        }
    }
}
#[cfg(feature = "cordl_class_OVRSpaceQuery+Options")]
cordl_type! {
    #[il2cpp("", "OVRSpaceQuery/Options", feature = "OVRSpaceQuery+Options")]
    struct OVRSpaceQuery_Options {
        fields {
            pub _MaxResults_k__BackingField: i32,
            pub _Timeout_k__BackingField: f64,
            pub _Location_k__BackingField: crate::GlobalNamespace::OVRSpace_StorageLocation,
            pub _QueryType_k__BackingField: crate::GlobalNamespace::OVRPlugin_SpaceQueryType,
            pub _ActionType_k__BackingField: crate::GlobalNamespace::OVRPlugin_SpaceQueryActionType,
            pub _componentType: crate::GlobalNamespace::OVRPlugin_SpaceComponentType,
            pub _uuidFilter: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>,
            pub _groupFilter: crate::System::Nullable_1<crate::System::Guid>,
        }
        consts {
            MaxUuidCount: i32 = 1024i32;
        }
        methods {
            inst fn ToQueryInfo() -> crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo;
            inst fn ToQueryInfo2() -> crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2;
            inst fn TryQuerySpaces(requestId: __il::ByRefMut<u64>) -> bool;
            static fn ValidateSingleFilter(uuidFilter: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>, componentFilter: crate::GlobalNamespace::OVRPlugin_SpaceComponentType, groupFilter: crate::System::Nullable_1<crate::System::Guid>);
            inst fn get_ActionType() -> crate::GlobalNamespace::OVRPlugin_SpaceQueryActionType;
            inst fn get_ComponentFilter() -> crate::GlobalNamespace::OVRPlugin_SpaceComponentType;
            inst fn get_GroupFilter() -> crate::System::Nullable_1<crate::System::Guid>;
            inst fn get_Location() -> crate::GlobalNamespace::OVRSpace_StorageLocation;
            inst fn get_MaxResults() -> i32;
            inst fn get_QueryType() -> crate::GlobalNamespace::OVRPlugin_SpaceQueryType;
            inst fn get_Timeout() -> f64;
            inst fn get_UuidFilter() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>;
            inst fn set_ActionType(value: crate::GlobalNamespace::OVRPlugin_SpaceQueryActionType);
            inst fn set_ComponentFilter(value: crate::GlobalNamespace::OVRPlugin_SpaceComponentType);
            inst fn set_GroupFilter(value: crate::System::Nullable_1<crate::System::Guid>);
            inst fn set_Location(value: crate::GlobalNamespace::OVRSpace_StorageLocation);
            inst fn set_MaxResults(value: i32);
            inst fn set_QueryType(value: crate::GlobalNamespace::OVRPlugin_SpaceQueryType);
            inst fn set_Timeout(value: f64);
            inst fn set_UuidFilter(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Guid>>);
        }
    }
}
#[cfg(feature = "cordl_class_OVRSpaceQuery+QueryInfoUnion")]
cordl_type! {
    #[il2cpp("", "OVRSpaceQuery/QueryInfoUnion", feature = "OVRSpaceQuery+QueryInfoUnion")]
    struct OVRSpaceQuery_QueryInfoUnion, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<80, u64>,
        }
        accessors {
            unsafe fn V1, set_V1: crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo = 0x0;
            unsafe fn V2, set_V2: crate::GlobalNamespace::OVRPlugin_SpaceQueryInfo2 = 0x0;
        }
    }
}
