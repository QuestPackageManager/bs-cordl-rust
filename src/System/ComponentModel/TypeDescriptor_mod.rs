use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+TypeDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptor", feature = "System+ComponentModel+TypeDescriptor")]
    class TypeDescriptor: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+ComponentModel+TypeDescriptor+AttributeFilterCacheItem")]
            pub AttributeFilterCacheItem = crate::System::ComponentModel::TypeDescriptor_AttributeFilterCacheItem;
            #[cfg(feature = "System+ComponentModel+TypeDescriptor+FilterCacheItem")]
            pub FilterCacheItem = crate::System::ComponentModel::TypeDescriptor_FilterCacheItem;
            #[cfg(feature = "System+ComponentModel+TypeDescriptor+IUnimplemented")]
            IUnimplemented = crate::System::ComponentModel::TypeDescriptor_IUnimplemented;
            #[cfg(feature = "System+ComponentModel+TypeDescriptor+MemberDescriptorComparer")]
            pub MemberDescriptorComparer = crate::System::ComponentModel::TypeDescriptor_MemberDescriptorComparer;
            #[cfg(feature = "System+ComponentModel+TypeDescriptor+MergedTypeDescriptor")]
            pub MergedTypeDescriptor = crate::System::ComponentModel::TypeDescriptor_MergedTypeDescriptor;
            #[cfg(feature = "System+ComponentModel+TypeDescriptor+TypeDescriptionNode")]
            pub TypeDescriptionNode = crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode;
            #[cfg(feature = "System+ComponentModel+TypeDescriptor+TypeDescriptorComObject")]
            pub TypeDescriptorComObject = crate::System::ComponentModel::TypeDescriptor_TypeDescriptorComObject;
            #[cfg(feature = "System+ComponentModel+TypeDescriptor+TypeDescriptorInterface")]
            pub TypeDescriptorInterface = crate::System::ComponentModel::TypeDescriptor_TypeDescriptorInterface;
        }
        methods {
            static fn AddProvider(provider: __il::Gc<crate::System::ComponentModel::TypeDescriptionProvider>, _cordl_type: __il::Gc<crate::System::Type>);
            static fn CheckDefaultProvider(_cordl_type: __il::Gc<crate::System::Type>);
            static fn CreateInstance(provider: __il::Gc<crate::System::IServiceProvider>, objectType: __il::Gc<crate::System::Type>, argTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn FilterMembers(members: __il::Gc<crate::System::Collections::IList>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::Collections::ArrayList>;
            static fn GetAssociation(_cordl_type: __il::Gc<crate::System::Type>, primary: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetAttributes_Il2CppObject1(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::AttributeCollection> = "GetAttributes";
            static fn GetAttributes_Il2CppObject__cordl_bool2(component: __il::Gc<__il::Il2CppObject>, noCustomTypeDesc: bool) -> __il::Gc<crate::System::ComponentModel::AttributeCollection> = "GetAttributes";
            static fn GetAttributes_Type0(componentType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::AttributeCollection> = "GetAttributes";
            static fn GetCache(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::IDictionary>;
            static fn GetConverter(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::TypeConverter>;
            static fn GetDescriptor_Il2CppObject__cordl_bool1(component: __il::Gc<__il::Il2CppObject>, noCustomTypeDesc: bool) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor> = "GetDescriptor";
            static fn GetDescriptor_Type_Il2CppString0(_cordl_type: __il::Gc<crate::System::Type>, typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor> = "GetDescriptor";
            static fn GetEvents_Il2CppObject1(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "GetEvents";
            static fn GetEvents_Il2CppObject_Il2CppArray__cordl_bool2(component: __il::Gc<__il::Il2CppObject>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>, noCustomTypeDesc: bool) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "GetEvents";
            static fn GetEvents_Type0(componentType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "GetEvents";
            static fn GetExtendedDescriptor(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>;
            static fn GetExtenderCollisionSuffix(member: __il::Gc<crate::System::ComponentModel::MemberDescriptor>) -> __il::Gc<__il::Il2CppString>;
            static fn GetNodeForBaseType(searchType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn GetPropertiesImpl(component: __il::Gc<__il::Il2CppObject>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>, noCustomTypeDesc: bool, noAttributes: bool) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection>;
            static fn GetProperties_Il2CppObject1(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            static fn GetProperties_Il2CppObject_Il2CppArray3(component: __il::Gc<__il::Il2CppObject>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            static fn GetProperties_Il2CppObject_Il2CppArray__cordl_bool4(component: __il::Gc<__il::Il2CppObject>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>, noCustomTypeDesc: bool) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            static fn GetProperties_Il2CppObject__cordl_bool2(component: __il::Gc<__il::Il2CppObject>, noCustomTypeDesc: bool) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            static fn GetProperties_Type0(componentType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "GetProperties";
            static fn GetProviderRecursive(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::TypeDescriptionProvider>;
            static fn GetReflectionType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn NodeFor_Il2CppObject2(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode> = "NodeFor";
            static fn NodeFor_Il2CppObject__cordl_bool3(instance: __il::Gc<__il::Il2CppObject>, createDelegator: bool) -> __il::Gc<crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode> = "NodeFor";
            static fn NodeFor_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode> = "NodeFor";
            static fn NodeFor_Type__cordl_bool1(_cordl_type: __il::Gc<crate::System::Type>, createDelegator: bool) -> __il::Gc<crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode> = "NodeFor";
            static fn PipelineAttributeFilter(pipelineType: i32, members: __il::Gc<crate::System::Collections::ICollection>, filter: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>, instance: __il::Gc<__il::Il2CppObject>, cache: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::System::Collections::ICollection>;
            static fn PipelineFilter(pipelineType: i32, members: __il::Gc<crate::System::Collections::ICollection>, instance: __il::Gc<__il::Il2CppObject>, cache: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::System::Collections::ICollection>;
            static fn PipelineInitialize(pipelineType: i32, members: __il::Gc<crate::System::Collections::ICollection>, cache: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::System::Collections::ICollection>;
            static fn PipelineMerge(pipelineType: i32, primary: __il::Gc<crate::System::Collections::ICollection>, secondary: __il::Gc<crate::System::Collections::ICollection>, instance: __il::Gc<__il::Il2CppObject>, cache: __il::Gc<crate::System::Collections::IDictionary>) -> __il::Gc<crate::System::Collections::ICollection>;
            static fn RaiseRefresh(_cordl_type: __il::Gc<crate::System::Type>);
            static fn Refresh(_cordl_type: __il::Gc<crate::System::Type>);
            static fn ShouldHideMember(member: __il::Gc<crate::System::ComponentModel::MemberDescriptor>, attribute: __il::Gc<crate::System::Attribute>) -> bool;
            static fn SortDescriptorArray(infos: __il::Gc<crate::System::Collections::IList>);
            static fn get_ComObjectType() -> __il::Gc<crate::System::Type>;
            static fn get_InterfaceType() -> __il::Gc<crate::System::Type>;
            static fn get_MetadataVersion() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+TypeDescriptor+AttributeFilterCacheItem")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptor/AttributeFilterCacheItem", feature = "System+ComponentModel+TypeDescriptor+AttributeFilterCacheItem")]
    class TypeDescriptor_AttributeFilterCacheItem: __il::Il2CppObject {
        fields {
            pub _filter: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>,
            pub FilteredMembers: __il::Gc<crate::System::Collections::ICollection>,
        }
        methods {
            inst fn IsValid(filter: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> bool;
            ctor fn New(filter: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>, filteredMembers: __il::Gc<crate::System::Collections::ICollection>);
            inst fn _ctor(filter: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>, filteredMembers: __il::Gc<crate::System::Collections::ICollection>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+TypeDescriptor+FilterCacheItem")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptor/FilterCacheItem", feature = "System+ComponentModel+TypeDescriptor+FilterCacheItem")]
    class TypeDescriptor_FilterCacheItem: __il::Il2CppObject {
        fields {
            pub _filterService: __il::Gc<crate::System::ComponentModel::Design::ITypeDescriptorFilterService>,
            pub FilteredMembers: __il::Gc<crate::System::Collections::ICollection>,
        }
        methods {
            inst fn IsValid(filterService: __il::Gc<crate::System::ComponentModel::Design::ITypeDescriptorFilterService>) -> bool;
            ctor fn New(filterService: __il::Gc<crate::System::ComponentModel::Design::ITypeDescriptorFilterService>, filteredMembers: __il::Gc<crate::System::Collections::ICollection>);
            inst fn _ctor(filterService: __il::Gc<crate::System::ComponentModel::Design::ITypeDescriptorFilterService>, filteredMembers: __il::Gc<crate::System::Collections::ICollection>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+TypeDescriptor+IUnimplemented")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptor/IUnimplemented", feature = "System+ComponentModel+TypeDescriptor+IUnimplemented")]
    interface TypeDescriptor_IUnimplemented, contract = TypeDescriptor_IUnimplemented_Methods {}
}
#[cfg(feature = "cordl_class_System+ComponentModel+TypeDescriptor+MemberDescriptorComparer")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptor/MemberDescriptorComparer", feature = "System+ComponentModel+TypeDescriptor+MemberDescriptorComparer")]
    class TypeDescriptor_MemberDescriptorComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
        }
        methods {
            inst fn Compare(left: __il::Gc<__il::Il2CppObject>, right: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+TypeDescriptor+MergedTypeDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptor/MergedTypeDescriptor", feature = "System+ComponentModel+TypeDescriptor+MergedTypeDescriptor")]
    class TypeDescriptor_MergedTypeDescriptor: __il::Il2CppObject {
        implements {
            crate::System::ComponentModel::ICustomTypeDescriptor,
        }
        fields {
            pub _primary: __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>,
            pub _secondary: __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>,
        }
        methods {
            ctor fn New(primary: __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>, secondary: __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>);
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetAttributes() -> __il::Gc<crate::System::ComponentModel::AttributeCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetAttributes";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetClassName() -> __il::Gc<__il::Il2CppString> = "System.ComponentModel.ICustomTypeDescriptor.GetClassName";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetComponentName() -> __il::Gc<__il::Il2CppString> = "System.ComponentModel.ICustomTypeDescriptor.GetComponentName";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetConverter() -> __il::Gc<crate::System::ComponentModel::TypeConverter> = "System.ComponentModel.ICustomTypeDescriptor.GetConverter";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetDefaultEvent() -> __il::Gc<crate::System::ComponentModel::EventDescriptor> = "System.ComponentModel.ICustomTypeDescriptor.GetDefaultEvent";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetDefaultProperty() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor> = "System.ComponentModel.ICustomTypeDescriptor.GetDefaultProperty";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEditor(editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "System.ComponentModel.ICustomTypeDescriptor.GetEditor";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEvents_0() -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetEvents";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEvents_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetEvents";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetProperties_0() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetProperties";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetProperties_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetProperties";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetPropertyOwner(pd: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> __il::Gc<__il::Il2CppObject> = "System.ComponentModel.ICustomTypeDescriptor.GetPropertyOwner";
            inst fn _ctor(primary: __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>, secondary: __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+TypeDescriptor+TypeDescriptionNode")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptor/TypeDescriptionNode", feature = "System+ComponentModel+TypeDescriptor+TypeDescriptionNode")]
    class TypeDescriptor_TypeDescriptionNode: crate::System::ComponentModel::TypeDescriptionProvider {
        fields {
            pub Next: __il::Gc<crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode>,
            pub Provider: __il::Gc<crate::System::ComponentModel::TypeDescriptionProvider>,
        }
        types {
            #[cfg(feature = "System+ComponentModel+TypeDescriptor+TypeDescriptionNode+DefaultExtendedTypeDescriptor")]
            pub DefaultExtendedTypeDescriptor = crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode_DefaultExtendedTypeDescriptor;
            #[cfg(feature = "System+ComponentModel+TypeDescriptor+TypeDescriptionNode+DefaultTypeDescriptor")]
            pub DefaultTypeDescriptor = crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode_DefaultTypeDescriptor;
        }
        methods {
            virtual(4) fn CreateInstance(provider: __il::Gc<crate::System::IServiceProvider>, objectType: __il::Gc<crate::System::Type>, argTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            virtual(5) fn GetCache(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Collections::IDictionary>;
            virtual(6) fn GetExtendedTypeDescriptor(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>;
            virtual(7) fn GetExtenderProviders(instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::ComponentModel::IExtenderProvider>>>;
            virtual(8) fn GetReflectionType(objectType: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Type>;
            virtual(9) fn GetTypeDescriptor(objectType: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::ICustomTypeDescriptor>;
            ctor fn New(provider: __il::Gc<crate::System::ComponentModel::TypeDescriptionProvider>);
            inst fn _ctor(provider: __il::Gc<crate::System::ComponentModel::TypeDescriptionProvider>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+ComponentModel+TypeDescriptor+TypeDescriptionNode+DefaultExtendedTypeDescriptor"
)]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptor/TypeDescriptionNode/DefaultExtendedTypeDescriptor", feature = "System+ComponentModel+TypeDescriptor+TypeDescriptionNode+DefaultExtendedTypeDescriptor")]
    struct TypeDescriptor_TypeDescriptionNode_DefaultExtendedTypeDescriptor {
        implements {
            crate::System::ComponentModel::ICustomTypeDescriptor,
        }
        fields {
            pub _node: __il::Gc<crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode>,
            pub _instance: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetAttributes() -> __il::Gc<crate::System::ComponentModel::AttributeCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetAttributes";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetClassName() -> __il::Gc<__il::Il2CppString> = "System.ComponentModel.ICustomTypeDescriptor.GetClassName";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetComponentName() -> __il::Gc<__il::Il2CppString> = "System.ComponentModel.ICustomTypeDescriptor.GetComponentName";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetConverter() -> __il::Gc<crate::System::ComponentModel::TypeConverter> = "System.ComponentModel.ICustomTypeDescriptor.GetConverter";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetDefaultEvent() -> __il::Gc<crate::System::ComponentModel::EventDescriptor> = "System.ComponentModel.ICustomTypeDescriptor.GetDefaultEvent";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetDefaultProperty() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor> = "System.ComponentModel.ICustomTypeDescriptor.GetDefaultProperty";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEditor(editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "System.ComponentModel.ICustomTypeDescriptor.GetEditor";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEvents_0() -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetEvents";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEvents_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetEvents";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetProperties_0() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetProperties";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetProperties_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetProperties";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetPropertyOwner(pd: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> __il::Gc<__il::Il2CppObject> = "System.ComponentModel.ICustomTypeDescriptor.GetPropertyOwner";
            inst fn _ctor(node: __il::Gc<crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode>, instance: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_System+ComponentModel+TypeDescriptor+TypeDescriptionNode+DefaultTypeDescriptor"
)]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptor/TypeDescriptionNode/DefaultTypeDescriptor", feature = "System+ComponentModel+TypeDescriptor+TypeDescriptionNode+DefaultTypeDescriptor")]
    struct TypeDescriptor_TypeDescriptionNode_DefaultTypeDescriptor {
        implements {
            crate::System::ComponentModel::ICustomTypeDescriptor,
        }
        fields {
            pub _node: __il::Gc<crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode>,
            pub _objectType: __il::Gc<crate::System::Type>,
            pub _instance: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetAttributes() -> __il::Gc<crate::System::ComponentModel::AttributeCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetAttributes";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetClassName() -> __il::Gc<__il::Il2CppString> = "System.ComponentModel.ICustomTypeDescriptor.GetClassName";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetComponentName() -> __il::Gc<__il::Il2CppString> = "System.ComponentModel.ICustomTypeDescriptor.GetComponentName";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetConverter() -> __il::Gc<crate::System::ComponentModel::TypeConverter> = "System.ComponentModel.ICustomTypeDescriptor.GetConverter";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetDefaultEvent() -> __il::Gc<crate::System::ComponentModel::EventDescriptor> = "System.ComponentModel.ICustomTypeDescriptor.GetDefaultEvent";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetDefaultProperty() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptor> = "System.ComponentModel.ICustomTypeDescriptor.GetDefaultProperty";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEditor(editorBaseType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "System.ComponentModel.ICustomTypeDescriptor.GetEditor";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEvents_0() -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetEvents";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetEvents_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::EventDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetEvents";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetProperties_0() -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetProperties";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetProperties_Il2CppArray1(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) -> __il::Gc<crate::System::ComponentModel::PropertyDescriptorCollection> = "System.ComponentModel.ICustomTypeDescriptor.GetProperties";
            inst fn System_ComponentModel_ICustomTypeDescriptor_GetPropertyOwner(pd: __il::Gc<crate::System::ComponentModel::PropertyDescriptor>) -> __il::Gc<__il::Il2CppObject> = "System.ComponentModel.ICustomTypeDescriptor.GetPropertyOwner";
            inst fn _ctor(node: __il::Gc<crate::System::ComponentModel::TypeDescriptor_TypeDescriptionNode>, objectType: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+TypeDescriptor+TypeDescriptorComObject")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptor/TypeDescriptorComObject", feature = "System+ComponentModel+TypeDescriptor+TypeDescriptorComObject")]
    class TypeDescriptor_TypeDescriptorComObject: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+ComponentModel+TypeDescriptor+TypeDescriptorInterface")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "TypeDescriptor/TypeDescriptorInterface", feature = "System+ComponentModel+TypeDescriptor+TypeDescriptorInterface")]
    class TypeDescriptor_TypeDescriptorInterface: __il::Il2CppObject {}
}
