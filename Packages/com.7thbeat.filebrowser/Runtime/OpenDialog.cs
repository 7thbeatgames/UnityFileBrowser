using System;
using System.Runtime.InteropServices;
using System.Text;
using Interop;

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

        /// <summary>
        /// Set the directory which the picker should open
        /// </summary>
        /// <param name="path"></param>
        public unsafe void SetInitialDirectory(string path)
        {
            var bytes = Encoding.UTF8.GetBytes(path);
            NativeFunctions.HandleResult(NativeFunctions.ufb_open_options_set_initial_directory(_ptr, bytes, (uint)bytes.Length));
        }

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
        public unsafe void SetTitle(string title)
        {
            var bytes = Encoding.UTF8.GetBytes(title);
            NativeFunctions.HandleResult(NativeFunctions.ufb_open_options_set_title(_ptr, bytes, (uint)bytes.Length));
        }

        /// <summary>
        /// Set the default file name in save dialog
        /// </summary>
        /// <param name="filename">file name to set</param>
        public unsafe void SetFileName(string filename)
        {
            var bytes = Encoding.UTF8.GetBytes(filename);
            NativeFunctions.HandleResult(NativeFunctions.ufb_open_options_set_initial_directory(_ptr, bytes, (uint)bytes.Length));
        }

        /// <summary>
        /// Add file extension filter for picker
        /// </summary>
        /// <param name="name">Name of the filter</param>
        /// <param name="extensions">Extension names of the filter</param>
        /// <exception cref="ArgumentNullException">thrown if either name or extensions is null</exception>
        public void AddFilter(string name, string[] extensions)
        {
            if (name == null) throw new ArgumentNullException(nameof(name));
            if (extensions == null) throw new ArgumentNullException(nameof(extensions));
            // NativeFunctions.file_dialog_add_filter(_ptr, name, extensions, extensions.Length);
        }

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