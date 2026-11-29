<script lang="ts">
	import type { DirectoryEntry, DirectorySummary } from '$lib/types';
	import { bytesToKB, joinPaths } from '$lib/util';

	let {
		entries,
		containingPath,
		summaries,
		path = $bindable(),
		onSelectDirectory,
	}: {
		entries: DirectoryEntry[],
		containingPath: string,
		summaries: DirectorySummary[],
		path: string,
		onSelectDirectory: (newPath: string) => void
	} = $props();

	const summaryFor = (name: string) => summaries?.find((s: DirectorySummary) => s.name === name);

	function selectDirectory(event: MouseEvent, entryName: string) {
		event.preventDefault();
		const newPath = joinPaths(containingPath, entryName);
		onSelectDirectory(newPath);
	}
</script>

<style lang="css">
	.directory {
		display: flex;
		flex-direction: column;
		margin: 0em 2em;
	}

	.directory .item {
		margin: 0.25em 0;
	}

	.directory a {
		border-radius: 0.25em;
		color: var(--link-color);
		padding: 0.25em 0.5em;
		text-decoration: none;
	}
</style>

<div class="directory">
	{entries.length} entries
	{#each entries as entry}
		<div class="item">
			{#if entry.entryType === 'directory'}
				<a
					href={joinPaths('/', containingPath, entry.name)}
					onclick={(event) => selectDirectory(event, entry.name)}>{entry.name}</a
				>
				{@const info = summaryFor(entry.name)}
				{#if info}
					<span class="summary">
						{info.fileCount ?? 0} files
						<small>{bytesToKB(info.size)}</small>
					</span>
				{/if}
			{:else}
				<a href={joinPaths('/image', containingPath, entry.name)}
					>{entry.name}</a
				>
			{/if}
		</div>
	{/each}
</div>
