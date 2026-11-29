<script lang="ts">
	import type { Thumbnail, DirectoryEntry, DirectorySummary } from '$lib/types';
    import { isDirectoryList, mapDirectoryEntry, mapThumbnail, compareDirectoryEntries, compareThumbnails } from './+page';
	import Breadcrumb from '$lib/breadcrumb.svelte';
	import Directory from '$lib/directory.svelte';
	import ImageGrid from '$lib/imagegrid.svelte';

	let thumbnails = $state([] as Thumbnail[]);
	let entries = $state([] as DirectoryEntry[]);
	let summaries = $state([] as DirectorySummary[]);

    let path = $state("/");
	let hasThumbnails = $state(false);
	let generateThumbnails = $state(false);
	let repairThumbnails = $state(false);

	$effect(() => {
		fetch(`/api/directory/info${path}`)
			.then((res) => {
				hasThumbnails = false;
				if (res.ok) {
					return res.json();
				}
			})
			.then((data) => {
				if (data) {
					if (data.length === 0) {
						return data;
					}

					if (isDirectoryList(data)) {
						entries = data
							.map(mapDirectoryEntry)
							.sort(compareDirectoryEntries);
					} else {
						hasThumbnails = true;
						thumbnails = data
							.map(mapThumbnail)
                    		.sort(compareThumbnails);
					}
				}
			})
			.catch((err) => {
				console.error('Error checking for thumbnail:', err);
			});
	});

	$effect(() => {
		if (generateThumbnails) {
			fetch(`/api/directory/thumbnail${path}`, { method: 'POST' })
				.then((res) => res.text())
				.then((data) => {
					console.log(data);
					generateThumbnails = false;
					// Re-fetch info to get the newly generated thumbnails
					fetch(`/api/directory/info${path}`).then(res => res.json()).then(data => {
						thumbnails = data.map(mapThumbnail).sort(compareThumbnails);
						hasThumbnails = true;
					});
				})
				.catch((err) => {
					console.error('Error generating thumbnails:', err);
					generateThumbnails = false;
				});
		}
	});

	$effect(() => {
		if (repairThumbnails) {
			fetch(`/api/directory/repair${path}`)
				.then((res) => res.text())
				.then((data) => {
					console.log(data);
					repairThumbnails = false;
					// Re-fetch info to get the repaired thumbnails
					fetch(`/api/directory/info${path}`).then(res => res.json()).then(data => {
						thumbnails = data.map(mapThumbnail).sort(compareThumbnails);
						hasThumbnails = true;
					});
				})
				.catch((err) => {
					console.error('Error repairing thumbnails:', err);
					repairThumbnails = false;
				});
		}
	});

	$effect(() => {
		fetch(`/api/directory/summary${path}`)
			.then((res) => res.json())
			.then((data) => {
				console.log(data);
				summaries = data.map((item: any) => ({
					name: item.name,
					fileCount: item.file_count,
					size: item.total_size
				}));
			})
			.catch((err) => {
				console.error('Error fetching directory summary:', err);
			});
	});

	function resetProperties() {
		hasThumbnails = false;
		thumbnails = [];
		entries = [];
		summaries = [];
	}

	function onGenerateThumbnails() {
		resetProperties();
		generateThumbnails = true;
	}

	function onSelectDirectory(newPath: string) {
		resetProperties();
		path = newPath;
	}

	function onRepairThumbnails() {
		resetProperties();
		repairThumbnails = true;
	}

	$inspect(hasThumbnails, path)
</script>

<Breadcrumb bind:path
	onGenerateThumbnails={onGenerateThumbnails}
	onSelectDirectory={onSelectDirectory}
	onRepairThumbnails={onRepairThumbnails}
	summaries={summaries} />

{#if hasThumbnails}
	<ImageGrid {path} bind:thumbnails />
{:else}
	<Directory
		containingPath={path}
		{entries}
		onSelectDirectory={onSelectDirectory}
		bind:path
		{summaries} />
{/if}