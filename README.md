# lucida-downloader

a multithreaded client for downloading music for free with
[lucida](https://lucida.to/).

<a href="https://brainmade.org/">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://brainmade.org/white-logo.svg">
    <img alt="Brainmade mark" src="https://brainmade.org/black-logo.svg">
  </picture>
</a>

## installation

```
cargo install --git https://github.com/jelni/lucida-downloader
```

## desktop app

Build both the desktop app and downloader with

```
cargo build --release --bins
```

Then run `target/release/lucida-desktop` (or `lucida-desktop.exe` on Windows).
The desktop app starts the accompanying `lucida` executable, so keep both
executables together or make `lucida` available on your `PATH`.

## usage

- find the albums you want to download on https://play.qobuz.com/ (requires an
  account, but provides superior experience) or https://www.qobuz.com/shop

- run
  ```
  lucida <urls>
  ```

```
Usage: lucida [OPTIONS] [URLS]...

Arguments:
  [URLS]...  URLs to download

Options:
  -f, --file <FILE>                    files to read URLs from
  -o, --output <OUTPUT>                custom path to download to
      --force                          overwrite already downloaded files
      --group-singles                  place all artist's singles in a "Singles" directory. their covers will not be downloaded
      --album-year <ALBUM_YEAR>        use "<album> (year)" or "(year) <album>" directory name [possible values: append, prepend]
      --flatten-directories            use "<artist> - <album>" format instead of nested "<artist>/<album>" directories
      --country <COUNTRY>              country to use accounts from [default: auto]
      --no-metadata                    disable metadata embedding by lucida
      --private                        hide tracks from recent downloads on lucida
      --album-workers <ALBUM_WORKERS>  amount of albums to download simultaneously [default: 1]
      --track-workers <TRACK_WORKERS>  amount of tracks to download simultaneously for each album [default: 4]
      --skip-tracks                    skip downloading tracks in the album
      --skip-cover                     skip downloading album cover
      --cf-clearance <CF_CLEARANCE>    set the cf_clearance cookie and the User-Agent header if Cloudflare is blocking your requests
      --user-agent <USER_AGENT>        the User-Agent header to use
  -h, --help                           Print help
```

> [!NOTE]  
> remember to support your favorite artists!
