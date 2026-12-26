# Put this project on GitHub

GitHub does not unpack a zip for you, so unzip it first. You get a folder named `vedora-pro`.

## Easiest: GitHub Desktop

1. Install [GitHub Desktop](https://desktop.github.com) and sign in.
2. Choose **File > Add local repository** and pick the unzipped `vedora-pro` folder.
3. It says the folder is not a repository yet. Press **create a repository**, then **Create repository**.
4. Press **Publish repository**. Untick **Keep this code private** if you want it public.

This way also uploads the hidden `.github` folder, which holds the recipe that builds your apps.

## Or on the website

GitHub's website takes at most 100 files at a time, so upload in two rounds.

1. On [github.com/new](https://github.com/new), name the repository `vedora-pro` and press **Create repository**.
2. Press **uploading an existing file**.
3. Open the unzipped folder. Drag in the `apps` folder only, wait for it to finish, and press **Commit changes**.
4. Press **Add file > Upload files** and drag in everything else, including `.github`, `.cargo` and `.gitignore`.
   On a Mac press Cmd+Shift+. to see them. On Linux press Ctrl+H. Windows shows them already.
5. Press **Commit changes**. Check that a `.github` folder is in the list.

## Then build the apps

Open the **Actions** tab, choose **Build Vedora Pro** and press **Run workflow**. When it finishes, the Windows, Linux and
Android files are at the bottom of the run, under **Artifacts**.
