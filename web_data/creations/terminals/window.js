globalThis.UwUWindowing = (() => {
  const window_template = document.getElementById("uwuwindowing-window")
  
  class Window {
    constructor(container, title) {
      this.container = container
      this.title = title
      this.window = window_template.content.cloneNode(true)
      this.window.querySelector(".title").textContent = title
      this.content = this.window.querySelector(".content")
      
      this.container.appendChild(this.window)
    }
    
    getContentElement() {
      return this.content
    }
  }
  
  return {
    Window
  }
})();
