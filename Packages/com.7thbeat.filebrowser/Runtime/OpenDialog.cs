using System;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using UnityFileDialog.Interop;

namespace UnityFileDialog
{
    public class OpenDialog : IDisposable
    {
        private readonly unsafe void* _ptr = CreatePointer();
        
        private static unsafe void* CreatePointer()
        {
            void* result;
            NativeFunctions.HandleResult(NativeFunctions.ufb_open_options_create(&result));
            return result;
        }
        
        public unsafe void SetFilters(params Filter[] filters) => NativeFunctions.HandleResult(NativeFunctions.ufb_save_options_set_filters(_ptr, filters.Select(x => new RawFilterIn(x)).ToArray(), (uint)filters.Length));

        /// <summary>
        /// Set the directory which the picker should open
        /// </summary>
        /// <param name="path"></param>
        public unsafe void SetInitialDirectory(string path) => NativeFunctions.HandleResult(NativeFunctions.ufb_open_options_set_initial_directory(_ptr, new RawStringIn(path)));

        /// <summary>
        /// Set the directory which the picker should open
        /// </summary>
        /// <param name="path"></param>
        public unsafe void SetDirectoryMode(bool enable)
        {
            NativeFunctions.HandleResult(NativeFunctions.ufb_open_options_set_directory_mode(_ptr, enable));
        }

        /// <summary>
        /// Set window title of picker
        /// </summary>
        /// <param name="title">the title to set</param>
        public unsafe void SetTitle(string title) => NativeFunctions.HandleResult(NativeFunctions.ufb_open_options_set_title(_ptr, new RawStringIn(title)));

        /// <summary>
        /// Set the default file name in save dialog
        /// </summary>
        /// <param name="filename">file name to set</param>
        public unsafe void SetFileName(string filename) => NativeFunctions.HandleResult(NativeFunctions.ufb_open_options_set_filename(_ptr, new RawStringIn(filename)));

        /// <summary>
        /// Opens a file picker dialog
        /// </summary>
        /// <returns>path of the picked file, null if selection is canceled</returns>
        public unsafe string Open()
        {
            RawString outStr;
            if (!NativeFunctions.HandleResult(NativeFunctions.ufb_platform_open(_ptr, &outStr))) return null;
            
            var value = outStr.GetValue();            
            outStr.Free();

            return value;
        }

        /// <summary>
        /// Opens a file picker dialog which allows multiple selection
        /// </summary>
        /// <returns>path array of picked files, null if selection is canceled</returns>
        public unsafe string[] OpenMulti()
        {
            RawStringArray outArr;
            if (!NativeFunctions.HandleResult(NativeFunctions.ufb_platform_open_multi(_ptr, &outArr))) return null;

            var value = outArr.GetValue();
            outArr.FreeAllContents();
            outArr.Free();

            return value;
        }

        /// <summary>
        /// Set whether to allow creating directory in the picker. Only works on macOS
        /// </summary>
        /// <param name="canCreate">whether to allow creating directory</param>
        public unsafe void SetCanCreateDirectories(bool canCreate) => NativeFunctions.HandleResult(NativeFunctions.ufb_open_options_set_can_create_directories(_ptr, canCreate));

        public unsafe void Dispose()
        {
            NativeFunctions.ufb_open_options_free(_ptr);
        }
    }
}