import { Form, Head, Link } from '@inertiajs/react';

interface Todo {
    id: number;
    title: string;
    completed_at: string | null;
}

interface Props {
    runtime: string;
    search: string;
    todos: Todo[];
}

export default function Index({ runtime, search, todos }: Props) {
    return (
        <>
            <Head title="Todos" />

            <main className="mx-auto flex min-h-screen max-w-xl flex-col gap-6 px-4 py-16 text-zinc-800">
                <header className="flex items-baseline justify-between">
                    <div className="flex flex-col gap-1">
                        <Link href="/" className="text-sm text-zinc-500 hover:text-zinc-800">
                            ← {runtime}
                        </Link>
                        <h1 className="text-2xl font-semibold">Todos</h1>
                    </div>
                    <p className="text-sm text-zinc-500">
                        {search ? `${todos.length} matching` : `Newest ${todos.length}`}
                    </p>
                </header>

                <Form action="/todos" method="post" resetOnSuccess className="flex flex-col gap-1">
                    {({ errors, processing }) => (
                        <>
                            <div className="flex gap-2">
                                <input
                                    name="title"
                                    placeholder="What needs doing?"
                                    autoFocus
                                    className="grow rounded-md border border-zinc-300 px-3 py-2 outline-none focus:border-zinc-500"
                                />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded-md bg-zinc-900 px-4 py-2 text-sm font-medium text-white disabled:opacity-50"
                                >
                                    Add
                                </button>
                            </div>
                            {errors.title && <p className="text-sm text-red-600">{errors.title}</p>}
                        </>
                    )}
                </Form>

                <Form action="/todos" method="get" className="flex gap-2" role="search">
                    <input
                        type="search"
                        name="search"
                        defaultValue={search}
                        placeholder="Search todos"
                        aria-label="Search todos"
                        className="grow rounded-md border border-zinc-300 px-3 py-2 text-sm outline-none focus:border-zinc-500"
                    />
                    <button type="submit" className="rounded-md border border-zinc-300 px-4 py-2 text-sm font-medium">
                        Search
                    </button>
                    {search && (
                        <Link href="/todos" className="self-center text-sm text-zinc-500 hover:text-zinc-800">
                            Clear
                        </Link>
                    )}
                </Form>

                {todos.length === 0 ? (
                    <p className="text-center text-sm text-zinc-500">
                        {search ? `No todos match "${search}".` : 'Nothing to do yet.'}
                    </p>
                ) : (
                    <ul className="divide-y divide-zinc-200 rounded-md border border-zinc-200">
                        {todos.map((todo) => (
                            <TodoItem key={todo.id} todo={todo} />
                        ))}
                    </ul>
                )}
            </main>
        </>
    );
}

function TodoItem({ todo }: { todo: Todo }) {
    const done = todo.completed_at !== null;

    return (
        <li className="flex items-center gap-3 px-3 py-2">
            <Link
                href={`/todos/${todo.id}/completion`}
                method={done ? 'delete' : 'post'}
                as="button"
                preserveScroll
                aria-label={done ? 'Mark as not done' : 'Mark as done'}
                className={`size-5 shrink-0 rounded border ${done ? 'border-zinc-900 bg-zinc-900' : 'border-zinc-400'}`}
            />
            <span className={`grow ${done ? 'text-zinc-400 line-through' : ''}`}>{todo.title}</span>
            <Link
                href={`/todos/${todo.id}`}
                method="delete"
                as="button"
                preserveScroll
                className="text-sm text-zinc-400 hover:text-red-600"
            >
                Delete
            </Link>
        </li>
    );
}
