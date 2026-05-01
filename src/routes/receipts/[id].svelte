<script lang="ts">
  import ReceiptDetail from '@/lib/components/receipts/ReceiptDetail.svelte';
  export let id: string;
</script>

<section class="section">
  <div class="container">
    <ReceiptDetail {id} />
  </div>
</section>
