const pickupDate = new Intl.DateTimeFormat('pt-BR', {
    timeZone: 'America/Santarem', dateStyle: 'short', timeStyle: 'short',
});
const pickupTime = new Intl.DateTimeFormat('pt-BR', {
    timeZone: 'America/Santarem', timeStyle: 'short',
});

export function windowLabel(from: string, until: string) {
    return `${pickupDate.format(new Date(from))} até ${pickupTime.format(new Date(until))}`;
}

export function formatDate(date: string) {
    const [year, month, day] = date.split('-');
    return `${day}/${month}/${year}`;
}

export function untilLabel(until: string) {
    return `até ${pickupDate.format(new Date(until))}`;
}
