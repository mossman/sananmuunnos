<script lang="ts">
  let { firstword, secondword, count }: { firstword: string; secondword: string; count: number } = $props();

  let liked = $state(false);
  let failed = $state(false);
  let added = $state(0);

  async function like(event: Event) {
    event.preventDefault();
    const response = await fetch("/api/like", {
      method: "POST",
      headers: {
        "content-type": "application/json"
      },
      body: JSON.stringify({
        'first': firstword,
        'second': secondword,
      })
    });

    if (response.ok) {
      liked = true;
      added += 1;
    } else {
      failed = true;
    }
  }

</script>

<tr class="bg-white border-b">
  <td class="py-4 px-6 text-sm font-medium text-gray-900 whitespace-nowrap">
      {firstword}
  </td>
  <td class="py-4 px-6 text-sm text-gray-500 whitespace-nowrap">
    {secondword}
  </td>
  <td class="py-4 px-6 text-sm font-medium text-right whitespace-nowrap">
    {count + added}
    {#if liked}
    💪
    {:else if failed}
    💩
    {:else}
    <a href={"#"} onclick={like} class="text-blue-600 hover:text-blue-900">🍺</a>
    {/if}
  </td>
</tr>


<style>

</style>
