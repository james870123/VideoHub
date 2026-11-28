<script setup lang="ts">
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
const busy=ref(false), result=ref('');
async function run(){busy.value=true;result.value='';try{result.value=JSON.stringify(await invoke('probe'),null,2)}catch(e){result.value=String(e)}finally{busy.value=false}}
</script>
<template><section><h1>HTTP 診斷</h1><p>公開測試端點：www.example.com。僅發送 HEAD，不下載內容、不跟隨轉址。</p><button :disabled="busy" @click="run">{{busy?'檢測中…':'開始連線測試'}}</button><pre style="white-space:pre-wrap;overflow-wrap:anywhere">{{result}}</pre><h2>驗證頁面測試案例</h2><pre>HTTP 403\ncf-mitigated: challenge\n分類：CHALLENGE（不解析內容）</pre><p>上方為固定示範案例，不是即時網路結果。</p></section></template>
