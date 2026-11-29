<script lang="ts">
	import wrenchIcon from '$lib/assets/wrench-tool.png';
	import repairIcon from '$lib/assets/refresh-page-option.png';
	import { bytesToKB } from '$lib/util';
	import type { DirectorySummary } from '$lib/types';

    let {
		onGenerateThumbnails,
		onSelectDirectory,
		onRepairThumbnails,
		path = $bindable(),
		summaries
	} : {
		onGenerateThumbnails: () => void,
		onSelectDirectory: (newPath: string) => void,
		onRepairThumbnails: () => void,
		path: string,
		summaries: DirectorySummary[]
	} = $props();

	function breadcrumbs() {
		const parts = path.split('/').filter((p: any) => p);
		const crumbs = [];
		let currentPath = '';
		for (const part of parts) {
			currentPath += `/${part}`;
			crumbs.push({ name: part, path: currentPath });
		}
		return crumbs;
	}

	function selectDirectory(e: Event, dir: string) {
		e.preventDefault();
		onSelectDirectory(dir);
	}
</script>

<style>
	#breadcrumb {
		border: 1px solid var(--border-color);
		display: flex;
		justify-content: space-between;
		font-size: 0.9em;
		padding: 1em;
	}
	#breadcrumb a {
		color: var(--link-color);
		text-decoration: none;
	}
	#breadcrumb a:hover {
		text-decoration: underline;
	}
</style>

<div id="breadcrumb">
	<div>
		<a href="/directory" onclick={(e) => selectDirectory(e, "/")}>Root</a> / 
		{#each breadcrumbs() as crumb, index}
			<a
				href="{crumb.path}"
				onclick={(e) => selectDirectory(e, crumb.path)}>
				{crumb.name}
			</a>
			{index < breadcrumbs().length - 1 ? ' / ' : ''}
		{/each}

		{#if summaries}
			<small>
				Directory: {summaries.length} &mdash;
				Total size: {bytesToKB(summaries.reduce((acc, s) => acc + s.size, 0))}
			</small>
		{/if}
	</div>
	<div>
		<a href="/" onclick={(e) => { e.preventDefault(); onRepairThumbnails(); }}>
			<img src={repairIcon} alt="Repair thumbnails" class="icon" />
			Repair thumbnails
		</a>
		<a href="/" onclick={(e) => { e.preventDefault(); onGenerateThumbnails(); }}>
			<img src={wrenchIcon} alt="Generate thumbnails" class="icon" />
			Generate thumbnails
		</a>
	</div>
</div>