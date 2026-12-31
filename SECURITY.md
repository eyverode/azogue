# Security Policy

## Supported Versions

| Version | Supported |
| ------- | --------- |
| [Latest release](https://github.com/eyverode/azogue/releases/latest) | Yes |
| Anything older | No |

Azogue never goes online, so it cannot tell you about a new version: get the [latest release](https://github.com/eyverode/azogue/releases/latest) before you report.

## Reporting a Vulnerability

Please don't report security vulnerabilities through public GitHub issues or pull requests.

Instead, report them through GitHub's [private vulnerability reporting](https://github.com/eyverode/azogue/security/advisories/new). You can find out more about the process [here](https://docs.github.com/en/code-security/security-advisories/guidance-on-reporting-and-writing-information-about-vulnerabilities/privately-reporting-a-security-vulnerability).

Say which version you used, the steps to repeat it and what someone could get from it. If a picture causes it, attach the file to the private report.

You should get a reply within 7 days. If the vulnerability is accepted, a fix will be released and a security advisory published, crediting you unless you ask not to be. If it's declined, you'll be told why.

Please don't disclose the vulnerability publicly until a fix has been released.

## What counts

- A picture that runs code when Azogue shows it or converts it.
- A file or folder name that makes Azogue write outside the folder you chose, or run a command.
- Anything that makes Azogue change, replace or delete one of your original pictures, or a file that was already there.
- Azogue connecting to the internet, for any reason.
- A `datos.json` that runs code when Azogue reads it.

## What doesn't

- A picture that Azogue refuses, or one so large that the program runs out of memory and closes. That is a [normal bug](https://github.com/eyverode/azogue/issues/new).
- What another program does with a picture you open from Azogue.
- Your favorites, tags and the paths of your folders being kept on your computer, unencrypted, in `%APPDATA%\vitrina\datos.json`.
- Windows warning that the publisher is unknown. The program isn't signed; `SHA256SUMS.txt`, in the same release, lets you check the download.
- A computer that is already under someone else's control.
