const DATE_FORMAT = new Intl.DateTimeFormat('en', { dateStyle: 'medium' });

export function formatDate(iso: string) {
    return DATE_FORMAT.format(new Date(iso));
}
