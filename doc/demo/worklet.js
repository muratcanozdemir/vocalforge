// Runs on the audio thread. It passes messages to the wasm module and copies out its blocks.
class VocalForge extends AudioWorkletProcessor {
  constructor(options) {
    super();
    const module = new WebAssembly.Module(options.processorOptions.wasm);
    this.wasm = new WebAssembly.Instance(module).exports;
    this.wasm.init(sampleRate);
    this.port.onmessage = ({ data: [name, ...args] }) => this.wasm[name](...args);
  }

  process(_inputs, [output]) {
    const count = this.wasm.render();
    const block = new Float32Array(this.wasm.memory.buffer, this.wasm.out(), count);
    for (const channel of output) channel.set(block);
    return true;
  }
}

registerProcessor("vocalforge", VocalForge);
