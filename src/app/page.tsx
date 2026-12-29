/* eslint-disable @next/next/no-img-element */
import release from "../../public/downloads/release.json";

const size = (bytes: number) =>
  bytes > 1_048_576 ? `${(bytes / 1_048_576).toFixed(1)} MB` : `${Math.round(bytes / 1024)} KB`;

const href = (name: string) => `/downloads/${name}`;

const works = [
  ["Captures as you copy", "Text, links, code, images and copied files. Copying the same thing twice does not create a duplicate."],
  ["Quick Search", "Press Alt+Shift+V, type, press Enter. The entry is back on your clipboard."],
  ["A real library", "Filter by type, pin, group into collections, bulk delete, export images."],
  ["Code that reads like code", "Syntax colours, line numbers, and a Myers diff between any two snippets."],
  ["Private by design", "No account, cloud or telemetry. Content password managers mark private is skipped."],
  ["Yours to control", "Pause capture, set retention limits, or erase everything."],
];

export default function Home() {
  const { installer, portable, source } = release.files;
  return (
    <main className="mx-auto max-w-5xl px-5 pb-20">
      <nav className="flex items-center justify-between py-5">
        <span className="flex items-center gap-2 font-bold tracking-[0.14em]">
          <span className="h-4 w-3 rounded-sm bg-accent" /> COPIER
        </span>
        <div className="flex gap-5 text-sm text-muted">
          <a href="#preview" className="hover:text-ink">Preview</a>
          <a href="#install" className="hover:text-ink">Install</a>
          <a href={href(source.name)} className="hover:text-ink">Source</a>
        </div>
      </nav>

      <header className="py-14">
        <h1 className="max-w-2xl text-4xl font-semibold leading-tight sm:text-5xl">
          Everything you copy, <span className="text-accent">findable again.</span>
        </h1>
        <p className="mt-5 max-w-xl text-lg text-muted">
          COPIER is an offline clipboard library for Windows 10 and 11. Keep copying with Ctrl+C. It remembers the rest.
        </p>
        <div className="mt-8 flex flex-wrap gap-3">
          <a href={href(installer.name)} download className="rounded-lg bg-accent px-5 py-3 font-semibold text-accent-ink">
            Download installer · {size(installer.bytes)}
          </a>
          <a href={href(portable.name)} download className="rounded-lg border border-line px-5 py-3 hover:border-muted">
            Portable zip · {size(portable.bytes)}
          </a>
        </div>
        <p className="mt-4 max-w-xl text-sm text-muted">
          Version {release.version} beta, x64. Unsigned, and not yet tested on a physical Windows PC.{" "}
          <a href="#install" className="underline">Read before installing.</a>
        </p>
      </header>

      <figure>
        <img
          src="/site/quick.png"
          alt="COPIER Quick Search showing a Rust snippet found by typing two words"
          width={760}
          height={480}
          className="mx-auto h-auto w-full max-w-[760px] rounded-xl border border-line"
        />
        <figcaption className="mt-3 text-center text-sm text-muted">
          Quick Search, captured from the running app (Linux test build of the same interface).
        </figcaption>
      </figure>

      <section className="mt-20 grid gap-x-10 gap-y-8 sm:grid-cols-2">
        {works.map(([title, body]) => (
          <div key={title} className="border-t border-line pt-4">
            <h2 className="font-semibold">{title}</h2>
            <p className="mt-1 text-muted">{body}</p>
          </div>
        ))}
      </section>
      <p className="mt-8 text-muted">
        <strong className="text-ink">Not in this version:</strong> OCR, audio playback and editing, and visual image difference.
        Audio files are captured as file references only.
      </p>

      <section id="preview" className="mt-20 scroll-mt-6">
        <h2 className="text-2xl font-semibold">Try the interface</h2>
        <p className="mt-2 mb-5 text-muted">
          This is the app&rsquo;s real interface running on sample data in your browser. It cannot watch your clipboard. Click inside
          it and paste to add an entry, or open Quick Search from its sidebar. Nothing is uploaded or saved.
        </p>
        <iframe
          src="/preview/index.html"
          title="Interactive COPIER preview with sample data"
          className="h-[600px] w-full rounded-xl border border-line"
          allow="clipboard-write"
        />
        <a href="/preview/index.html" className="mt-2 inline-block text-sm text-muted underline">Open the preview full screen</a>
      </section>

      <section id="install" className="mt-20 scroll-mt-6 space-y-4">
        <h2 className="text-2xl font-semibold">Before you install</h2>
        <ul className="list-disc space-y-2 pl-5 text-muted">
          <li>
            This first build was compiled on Linux. The engine and Windows clipboard code passed tests under Wine, but the full app
            has not been run on real Windows yet. Expect rough edges.
          </li>
          <li>It is not code-signed. SmartScreen will warn you: choose &ldquo;More info&rdquo;, then &ldquo;Run anyway&rdquo;.</li>
          <li>It needs Microsoft WebView2 (included with Windows 11). The installer downloads it if missing; the portable zip does not.</li>
          <li>History is stored on your PC without encryption.</li>
        </ul>
        <h3 className="pt-4 font-semibold">SHA-256 checksums</h3>
        <dl className="space-y-3 text-sm">
          {[installer, portable, source].map((f) => (
            <div key={f.name}>
              <dt>
                <a href={href(f.name)} download className="underline">{f.name}</a>
                <span className="text-muted"> · {size(f.bytes)}</span>
              </dt>
              <dd className="break-all font-mono text-xs text-muted">{f.sha256}</dd>
            </div>
          ))}
        </dl>
      </section>

      <footer className="mt-20 border-t border-line pt-5 text-sm text-muted">
        MIT licensed · Built {release.built} ·{" "}
        <a href="/downloads/THIRD_PARTY_LICENSES.txt" className="underline">Third-party licences</a>
      </footer>
    </main>
  );
}
