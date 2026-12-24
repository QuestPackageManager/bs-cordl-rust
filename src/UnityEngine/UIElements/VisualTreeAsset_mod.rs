use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeAsset", feature = "UnityEngine+UIElements+VisualTreeAsset")]
    class VisualTreeAsset: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_ImportedWithErrors: bool,
            pub m_HasEditorElements: bool,
            pub m_HasUpdatedUrls: bool,
            pub m_ImportedWithWarnings: bool,
            pub m_Usings: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::VisualTreeAsset_UsingEntry>>,
            pub inlineSheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>,
            pub m_VisualTree: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>,
            pub m_AssetEntries: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::VisualTreeAsset_AssetEntry>>,
            pub m_Slots: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::VisualTreeAsset_SlotDefinition>>,
            pub m_ContentContainerId: i32,
            pub m_ContentHash: i32,
        }
        consts {
            TemplateAliasExistsError: &'static str = "VisualTreeAsset: could not register a template alias for asset `{0}`, alias is already defined for asset \\'{1}\\'";
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+VisualTreeAsset+AssetEntry")]
            pub AssetEntry = crate::UnityEngine::UIElements::VisualTreeAsset_AssetEntry;
            #[cfg(feature = "UnityEngine+UIElements+VisualTreeAsset+SlotDefinition")]
            pub SlotDefinition = crate::UnityEngine::UIElements::VisualTreeAsset_SlotDefinition;
            #[cfg(feature = "UnityEngine+UIElements+VisualTreeAsset+SlotUsageEntry")]
            pub SlotUsageEntry = crate::UnityEngine::UIElements::VisualTreeAsset_SlotUsageEntry;
            #[cfg(feature = "UnityEngine+UIElements+VisualTreeAsset+UsingEntry")]
            pub UsingEntry = crate::UnityEngine::UIElements::VisualTreeAsset_UsingEntry;
            #[cfg(feature = "UnityEngine+UIElements+VisualTreeAsset+UsingEntryComparer")]
            pub UsingEntryComparer = crate::UnityEngine::UIElements::VisualTreeAsset_UsingEntryComparer;
        }
        methods {
            inst fn AddElementOfType(parent: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>, fullTypeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>;
            inst fn AddElementToDocument(vea: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>, parent: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>;
            inst fn AddUxmlObject(parent: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>, fieldUxmlName: __il::Gc<__il::Il2CppString>, fullTypeName: __il::Gc<__il::Il2CppString>, xmlNamespace: crate::UnityEngine::UIElements::UxmlNamespaceDefinition) -> __il::Gc<crate::UnityEngine::UIElements::UxmlObjectAsset>;
            inst fn AssetEntryExists(path: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn AssignClassListFromAssetToElement(asset: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn AssignStyleSheetFromAssetToElement(asset: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>, element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn Awake__Internal();
            inst fn CloneSetupRecursively(asset: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>, context: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn CloneTree_0() -> __il::Gc<crate::UnityEngine::UIElements::TemplateContainer> = "CloneTree";
            inst fn CloneTree_Il2CppString1(bindingPath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::TemplateContainer> = "CloneTree";
            inst fn CloneTree_VisualElement2(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) = "CloneTree";
            inst fn CloneTree_VisualElement_ByRefMut_ByRefMut3(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, firstElementIndex: __il::ByRefMut<i32>, elementAddedCount: __il::ByRefMut<i32>) = "CloneTree";
            inst fn CloneTree_VisualElement_CreationContext4(target: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, cc: crate::UnityEngine::UIElements::CreationContext) = "CloneTree";
            static fn Create(asset: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>, ctx: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn DepthFirstTraversalIndexOf(uxmlAsset: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>) -> i32;
            inst fn DepthFirstTraversalOfType<T>() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>>;
            inst fn DepthFirstTraversal_0() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::UxmlAsset>>> = "DepthFirstTraversal";
            inst fn DepthFirstTraversal_UxmlAsset1(asset: __il::Gc<crate::UnityEngine::UIElements::UxmlAsset>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::UxmlAsset>>> = "DepthFirstTraversal";
            inst fn GenerateNewId(vea: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>) -> i32;
            inst fn GetAssetType(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            inst fn GetAsset_Il2CppString0<T>(path: __il::Gc<__il::Il2CppString>) -> T = "GetAsset";
            inst fn GetAsset_Type1(path: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::Object> = "GetAsset";
            inst fn GetNextChildSerialNumber() -> i32;
            inst fn GetNextUxmlAssetId(parentId: i32) -> i32;
            inst fn GetOrCreateInlineStyleSheet() -> __il::Gc<crate::UnityEngine::UIElements::StyleSheet>;
            inst fn GetUxmlObjectFactory(uxmlObjectAsset: __il::Gc<crate::UnityEngine::UIElements::UxmlObjectAsset>) -> __il::Gc<crate::UnityEngine::UIElements::IBaseUxmlObjectFactory>;
            inst fn GetUxmlObjects<T>(asset: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext) -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            inst fn InsertUsingEntry(entry: crate::UnityEngine::UIElements::VisualTreeAsset_UsingEntry);
            inst fn Instantiate_0() -> __il::Gc<crate::UnityEngine::UIElements::TemplateContainer> = "Instantiate";
            inst fn Instantiate_Il2CppString1(bindingPath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::TemplateContainer> = "Instantiate";
            ctor fn New();
            inst fn RegisterAssetEntry(path: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, asset: __il::Gc<crate::UnityEngine::Object>);
            inst fn RegisterTemplate_Il2CppString0(templateName: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>) = "RegisterTemplate";
            inst fn RegisterTemplate_VisualTreeAsset1(templateName: __il::Gc<__il::Il2CppString>, asset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>) = "RegisterTemplate";
            inst fn RemoveUsingEntry(entry: crate::UnityEngine::UIElements::VisualTreeAsset_UsingEntry);
            inst fn ReparentElementInDocument(vea: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>, newParent: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>, index: i32) -> __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>;
            inst fn ResolveTemplate(templateName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>;
            inst fn SetRootAsset(root: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>);
            inst fn SetupReferences();
            inst fn Swallow(parent: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>, other: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            static fn SwallowStyleRule(previous: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>, next: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>, vea: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>);
            inst fn TemplateExists(templateName: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn TransferAssetEntries(otherVta: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>);
            inst fn TryGetSlotInsertionPoint(insertionPointId: i32, slotName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn TryGetUsingEntry(templateName: __il::Gc<__il::Il2CppString>, entry: __il::ByRefMut<crate::UnityEngine::UIElements::VisualTreeAsset_UsingEntry>) -> bool;
            inst fn TryRegisterTemplate(templateName: __il::Gc<__il::Il2CppString>, asset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>) -> bool;
            inst fn TryUnregisterTemplate(templateName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn UpdateUxmlObjectAssetsParentId(visualElementAsset: __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>);
            static fn _Create_g__CreateError_80_0(arg0: __il::ByRefMut<__il::ValueTypePadding<8>>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement> = "<Create>g__CreateError|80_0";
            inst fn _ctor() = ".ctor";
            inst fn get_contentContainerId() -> i32;
            inst fn get_contentHash() -> i32;
            inst fn get_hasEditorElements() -> bool;
            inst fn get_importedWithErrors() -> bool;
            inst fn get_importedWithWarnings() -> bool;
            inst fn get_importerWithUpdatedUrls() -> bool;
            inst fn get_slots() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::VisualTreeAsset_SlotDefinition>>;
            inst fn get_stylesheets() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::StyleSheet>>>;
            inst fn get_templateDependencies() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>>>;
            inst fn get_usings() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::VisualTreeAsset_UsingEntry>>;
            inst fn get_visualTree() -> __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>;
            inst fn get_visualTreeNoAlloc() -> __il::Gc<crate::UnityEngine::UIElements::VisualElementAsset>;
            inst fn set_contentContainerId(value: i32);
            inst fn set_contentHash(value: i32);
            inst fn set_hasEditorElements(value: bool);
            inst fn set_importedWithErrors(value: bool);
            inst fn set_importedWithWarnings(value: bool);
            inst fn set_importerWithUpdatedUrls(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeAsset+AssetEntry")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeAsset/AssetEntry", feature = "UnityEngine+UIElements+VisualTreeAsset+AssetEntry")]
    struct VisualTreeAsset_AssetEntry {
        fields {
            pub m_Path: __il::Gc<__il::Il2CppString>,
            pub m_TypeFullName: __il::Gc<__il::Il2CppString>,
            pub m_AssetReference: crate::UnityEngine::LazyLoadReference_1<__il::Gc<crate::UnityEngine::Object>>,
            pub m_InstanceID: i32,
            pub m_CachedType: __il::Gc<crate::System::Type>,
        }
        methods {
            inst fn _ctor(path: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, asset: __il::Gc<crate::UnityEngine::Object>) = ".ctor";
            inst fn get_asset() -> __il::Gc<crate::UnityEngine::Object>;
            inst fn get_path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_type() -> __il::Gc<crate::System::Type>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeAsset+SlotDefinition")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeAsset/SlotDefinition", feature = "UnityEngine+UIElements+VisualTreeAsset+SlotDefinition")]
    struct VisualTreeAsset_SlotDefinition {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub insertionPointId: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeAsset+SlotUsageEntry")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeAsset/SlotUsageEntry", feature = "UnityEngine+UIElements+VisualTreeAsset+SlotUsageEntry")]
    struct VisualTreeAsset_SlotUsageEntry {
        fields {
            pub slotName: __il::Gc<__il::Il2CppString>,
            pub assetId: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeAsset+UsingEntry")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeAsset/UsingEntry", feature = "UnityEngine+UIElements+VisualTreeAsset+UsingEntry")]
    struct VisualTreeAsset_UsingEntry {
        fields {
            pub alias: __il::Gc<__il::Il2CppString>,
            pub path: __il::Gc<__il::Il2CppString>,
            pub asset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>,
        }
        methods {
            inst fn _ctor_Il2CppString0(alias: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_VisualTreeAsset1(alias: __il::Gc<__il::Il2CppString>, asset: __il::Gc<crate::UnityEngine::UIElements::VisualTreeAsset>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+VisualTreeAsset+UsingEntryComparer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "VisualTreeAsset/UsingEntryComparer", feature = "UnityEngine+UIElements+VisualTreeAsset+UsingEntryComparer")]
    class VisualTreeAsset_UsingEntryComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IComparer_1<crate::UnityEngine::UIElements::VisualTreeAsset_UsingEntry>,
        }
        methods {
            inst fn Compare(x: crate::UnityEngine::UIElements::VisualTreeAsset_UsingEntry, y: crate::UnityEngine::UIElements::VisualTreeAsset_UsingEntry) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
