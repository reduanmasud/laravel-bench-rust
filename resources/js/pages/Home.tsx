import { Head, Link } from '@inertiajs/react';

interface Props {
    runtime: string;
    frameworkVersion: string;
}

const endpoints = [
    { path: '/api/plaintext', test: 'Plain text', what: 'Routing and a text response, no database' },
    { path: '/api/json', test: 'JSON', what: 'Encode a small JSON object, no database' },
    { path: '/api/db', test: 'Single query', what: 'Read one random row from the worlds table' },
    { path: '/api/queries?queries=20', test: 'Multiple queries', what: 'Read 20 random rows, one query each' },
    { path: '/api/worlds', test: 'List', what: 'Read 100 rows in one ordered query' },
    { path: '/todos', test: 'Full page', what: 'Session, Inertia render and a todos query' },
];

export default function Home({ runtime, frameworkVersion }: Props) {
    return (
        <>
            <Head title="Benchmark" />

            <main className="mx-auto flex min-h-screen max-w-3xl flex-col gap-8 px-4 py-16 text-zinc-800">
                <header className="flex flex-col gap-2">
                    <p className="text-sm font-medium tracking-wide text-zinc-500 uppercase">Laravel benchmark app</p>
                    <h1 className="text-4xl font-semibold">{runtime}</h1>
                    <p className="text-zinc-600">
                        Framework version {frameworkVersion}. The same app, routes and data run on Laravel PHP, Laravel
                        Go and Laravel Rust, so each endpoint can be load-tested side by side.
                    </p>
                </header>

                <section className="overflow-hidden rounded-md border border-zinc-200">
                    <table className="w-full text-left text-sm">
                        <thead className="bg-zinc-50 text-zinc-500">
                            <tr>
                                <th className="px-4 py-2 font-medium">Test</th>
                                <th className="px-4 py-2 font-medium">Endpoint</th>
                                <th className="px-4 py-2 font-medium">What it measures</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-zinc-200">
                            {endpoints.map((endpoint) => (
                                <tr key={endpoint.path}>
                                    <td className="px-4 py-2 font-medium">{endpoint.test}</td>
                                    <td className="px-4 py-2">
                                        <a
                                            href={endpoint.path}
                                            className="font-mono text-zinc-900 underline underline-offset-2"
                                        >
                                            {endpoint.path}
                                        </a>
                                    </td>
                                    <td className="px-4 py-2 text-zinc-600">{endpoint.what}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </section>

                <Link
                    href="/todos"
                    className="self-start rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white"
                >
                    Open the todo app
                </Link>
            </main>
        </>
    );
}
