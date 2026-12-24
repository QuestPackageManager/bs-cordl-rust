use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GridView")]
cordl_type! {
    #[il2cpp("", "GridView", feature = "GridView")]
    class GridView: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _contentTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _columnCount: i32,
            pub _visibleColumnCount: i32,
            pub _dataSource: __il::Gc<crate::GlobalNamespace::GridView_IDataSource>,
            pub _rowCount: i32,
            pub _availableCellsPerPrefabDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Component>, __il::Gc<crate::System::Collections::Generic::Queue_1<__il::Gc<crate::UnityEngine::Component>>>>>,
            pub _spawnedCellsPerPrefabDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::Component>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Component>>>>>,
            pub _cellsEnumerator_k__BackingField: __il::Gc<crate::GlobalNamespace::GridView_GridViewCellsEnumerator>,
        }
        types {
            #[cfg(feature = "GridView+GridViewCellsEnumerator")]
            pub GridViewCellsEnumerator = crate::GlobalNamespace::GridView_GridViewCellsEnumerator;
            #[cfg(feature = "GridView+IDataSource")]
            IDataSource = crate::GlobalNamespace::GridView_IDataSource;
        }
        methods {
            inst fn GetActiveCellsForCellPrefab(prefab: __il::Gc<crate::UnityEngine::Component>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Component>>>;
            inst fn GetReusableCellView<T>(prefab: __il::Gc<crate::UnityEngine::Component>) -> T;
            ctor fn New();
            inst fn ReloadData();
            inst fn SetDataSource(newDataSource: __il::Gc<crate::GlobalNamespace::GridView_IDataSource>, reloadData: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_cellsEnumerator() -> __il::Gc<crate::GlobalNamespace::GridView_GridViewCellsEnumerator>;
            inst fn get_columnCount() -> i32;
            inst fn get_contentTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn get_dataSource() -> __il::Gc<crate::GlobalNamespace::GridView_IDataSource>;
            inst fn get_rowCount() -> i32;
            inst fn get_visibleColumnCount() -> i32;
            inst fn set_cellsEnumerator(value: __il::Gc<crate::GlobalNamespace::GridView_GridViewCellsEnumerator>);
        }
    }
}
#[cfg(feature = "cordl_class_GridView+GridViewCellsEnumerator")]
cordl_type! {
    #[il2cpp("", "GridView/GridViewCellsEnumerator", feature = "GridView+GridViewCellsEnumerator")]
    class GridView_GridViewCellsEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Component>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _gridView: __il::Gc<crate::GlobalNamespace::GridView>,
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::UnityEngine::Component>>>;
            ctor fn New(gridView: __il::Gc<crate::GlobalNamespace::GridView>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(gridView: __il::Gc<crate::GlobalNamespace::GridView>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GridView+IDataSource")]
cordl_type! {
    #[il2cpp("", "GridView/IDataSource", feature = "GridView+IDataSource")]
    interface GridView_IDataSource, contract = GridView_IDataSource_Methods {
        methods {
            virtual(3) fn CellForIdx(gridView: __il::Gc<crate::GlobalNamespace::GridView>, idx: i32) -> __il::Gc<crate::UnityEngine::Component>;
            virtual(2) fn get_cellHeight() -> f32;
            virtual(1) fn get_cellWidth() -> f32;
            virtual(0) fn get_numberOfCells() -> i32;
        }
    }
}
