// import init, * as aoc from "./pkg/adventofcode2022.js";
importScripts("../pkg/adventofcode2022.js");
const aoc = wasm_bindgen;

function report(id, result, message, time) {
    self.postMessage({ id, result, message, time });

}
function parse(event) {
    const data = event.data;
    const funcName = `day${data.day}_part_${data.part}`;
    const func = aoc[funcName];
    if (!func) {
        report(data.id, false, `The solution for ${funcName} does not exist.`, 0);
        return;
    }
    let success = false;
    let message = "error";
    const startTime = performance.now();
    try {
        message = func(data.input);
        success = true;
    } catch (e) {
        message = e;
    }
    const endTime = performance.now();
    report(data.id, success, message, endTime - startTime);
}
async function init() {
    await aoc("../pkg/adventofcode2022_bg.wasm");
    self.onmessage = parse;
}
init();