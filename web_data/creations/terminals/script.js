const termWin = new UwUWindowing.Window(document.body, "Hi!")
const term = new Terminal()
const fitAddon = new FitAddon.FitAddon()

term.loadAddon(fitAddon)

term.open(termWin.getContentElement())
fitAddon.fit()
term.write('Hello from \x1B[1;3;31mxterm.js\x1B[0m Dont bother to type, nothing is reading x3')
