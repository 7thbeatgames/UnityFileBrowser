using System.IO;
using TMPro;
using UnityEngine;
using UnityFileDialog;

public class Test : MonoBehaviour
{
    public TMP_Text pickedFileText;

    public void RevealFile()
    {
        FileBrowser.Reveal(Path.Combine(Application.persistentDataPath));
    }

    public void PickFile()
    {
        using var dialog = new OpenDialog();
        dialog.SetInitialDirectory(Application.dataPath);
        dialog.SetFilters(new Filter { Name = "ADOFAI Level", Extensions = new[] { "adofai" } });

        var path = dialog.Open();
        pickedFileText.text = $"Picked file: {path ?? "NONE"}";
    }

    public void PickMultipleFiles()
    {
        using var dialog = new OpenDialog();
        dialog.SetInitialDirectory(Application.dataPath);
        var paths = dialog.OpenMulti();
        var display = paths == null ? "NONE" : string.Join(", ", paths);
        pickedFileText.text = $"Picked files: {display}";
    }

    public void PickFolder()
    {
        using var dialog = new OpenDialog();
        dialog.SetTitle("야호?");
        dialog.SetInitialDirectory(Application.dataPath);
        dialog.SetCanCreateDirectories(true);
        dialog.SetDirectoryMode(true);
        var path = dialog.Open();
        pickedFileText.text = $"Picked folder: {path ?? "NONE"}";
    }

    public void PickMultipleFolders()
    {
        using var dialog = new OpenDialog();
        dialog.SetInitialDirectory(Application.dataPath);
        dialog.SetDirectoryMode(true);
        dialog.SetCanCreateDirectories(false);
        var paths = dialog.OpenMulti();
        var display = paths == null ? "NONE" : string.Join(", ", paths);
        pickedFileText.text = $"Picked folders: {display}";
    }

    public void SaveFile()
    {
        using var dialog = new SaveDialog();
        dialog.SetInitialDirectory(Application.dataPath);
        dialog.SetFilters(new Filter { Name = "Text File", Extensions = new[] { "txt" } });
        dialog.SetFileName("sans.txt");
        dialog.SetTitle("Wow let's save the file!!");
        var path = dialog.Save();
        pickedFileText.text = $"Saved file: {path ?? "NONE"}";
    }
}