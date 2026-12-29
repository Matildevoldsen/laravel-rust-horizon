import { Link } from '@inertiajs/react';
import { ArrowUpRight, Check, Download, Link2, Shuffle } from 'lucide-react';
import { useEffect, useState } from 'react';

const themes = {
    amber: ['Golden hour', '#ff9459', '#bf5946', '#352337'],
    alpine: ['Alpine blue', '#98d9ed', '#488aa2', '#092637'],
    rose: ['Rose dusk', '#ffaec2', '#aa6189', '#412757'],
    forest: ['Evergreen', '#c8d797', '#6b9763', '#164449'],
    indigo: ['Moonlight', '#6878c5', '#424795', '#141736'],
} as const;

interface Props {
    theme: keyof typeof themes;
    seed: number;
    next: number;
}

export default function Horizon({ theme, seed, next }: Props) {
    const [message, setMessage] = useState('');
    const image = '/art/' + theme + '/' + seed;

    async function share() {
        try {
            await navigator.clipboard.writeText(window.location.href);
            setMessage('Link copied');
        } catch {
            setMessage('Clipboard unavailable');
        }
    }

    useEffect(() => {
        if (!message) return;
        const timeout = setTimeout(() => setMessage(''), 1800);
        return () => clearTimeout(timeout);
    }, [message]);

    return (
        <main>
            <header>
                <h1>
                    <img src="/icon.svg" alt="" />
                    Horizon
                </h1>
                <a className="framework" href="https://laravel.com/rust" target="_blank" rel="noreferrer">
                    Laravel Rust <ArrowUpRight size={16} />
                </a>
            </header>
            <figure>
                <img
                    className="landscape"
                    src={image}
                    alt={'A mountain lake framed by pines in the ' + themes[theme][0].toLowerCase() + ' palette'}
                />
            </figure>
            <footer>
                <div className="themes">
                    <nav aria-label="Colour theme">
                        {Object.entries(themes).map(([key, [name, sky, ridge, forest]]) => (
                            <Link
                                key={key}
                                title={name}
                                aria-label={name}
                                aria-current={key === theme ? 'page' : undefined}
                                href={'/scene/' + key + '/' + seed}
                                preserveScroll
                            >
                                <svg viewBox="0 0 36 36" aria-hidden="true">
                                    <rect width="36" height="36" fill={sky} />
                                    <circle cx="21" cy="12" r="6" fill="#fff4d2" />
                                    <path d="M0 12 21 23 36 15V36H0Z" fill={ridge} />
                                    <path d="M0 20 14 26 36 19V36H0Z" fill={forest} />
                                </svg>
                            </Link>
                        ))}
                    </nav>
                    <div className="details">
                        <strong>{themes[theme][0]}</strong>
                        <span>3840 × 2160</span>
                    </div>
                </div>
                <div className="actions">
                    <button onClick={() => void share()} title="Copy link" aria-label="Copy link">
                        {message === 'Link copied' ? <Check /> : <Link2 />}
                        {message && <span role="status">{message}</span>}
                    </button>
                    <Link href={'/scene/' + theme + '/' + next} preserveScroll>
                        <Shuffle />
                        Shuffle
                    </Link>
                    <a className="primary" href={image + '/download'} download>
                        <Download />
                        Download SVG
                    </a>
                </div>
            </footer>
        </main>
    );
}
