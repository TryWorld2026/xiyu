function t(i){const n=window.__aipayMonitorContext?.getDeviceInfo().vid;if(!n)return i;const e=new URL(i);return e.searchParams.set("vid",n),e.href}export{t as w};
