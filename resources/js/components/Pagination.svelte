<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    let { path, next, q = '' }: { path: string; next?: number; q?: string } = $props();
</script>

{#if next}
    <div class="row">
        <Link class="button secondary" href={`${path}?before=${next}&q=${encodeURIComponent(q)}`}>Próxima página</Link>
    </div>
{/if}
