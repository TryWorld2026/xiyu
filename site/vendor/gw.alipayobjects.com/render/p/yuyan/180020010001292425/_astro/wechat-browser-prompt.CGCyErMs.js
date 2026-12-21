function e(){return/MicroMessenger/i.test(navigator.userAgent)}function r(){const t=document.createElement("dialog");return t.className="wechatBrowserPrompt",t.innerHTML=`
    <form method="dialog">
      <p>请点击右上角<strong>「···」</strong>，选择<strong>「用默认浏览器打开」</strong>。</p>
      <button type="submit" autofocus aria-label="关闭提示">×</button>
    </form>`,t.setAttribute("aria-label",t.querySelector("p").textContent),t}export{r as c,e as i};
