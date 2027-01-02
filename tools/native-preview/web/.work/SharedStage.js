import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, renderSlot as _renderSlot, normalizeStyle as _normalizeStyle, withCtx as _withCtx, createVNode as _createVNode, openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString } from "vue";
const _hoisted_1 = {
  class: "weft-shared-stage weft-zstack",
  style: { width: "100%", height: "100%", background: "var(--weft-color-ink)" }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-hair)", width: "100%", height: "100%", "justify-content": "center" }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-hair)",
    width: "100%",
    flex: "1 1 0%",
    "min-height": "0",
    "justify-content": "center"
  }
};
const _hoisted_4 = {
  key: 0,
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-hair)",
    width: "100%",
    flex: "1 1 0%",
    "min-height": "0",
    "justify-content": "center"
  }
};
import { ref } from "vue";
import Tappable from "./Tappable.js";
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "SharedStage",
  props: {
    count: { type: Number, required: false, default: 2 },
    intro: { type: Boolean, required: false, default: false },
    vsWord: { type: String, required: false, default: "" },
    labelFirst: { type: String, required: false, default: "" },
    labelSecond: { type: String, required: false, default: "" },
    labelThird: { type: String, required: false, default: "" },
    labelFourth: { type: String, required: false, default: "" }
  },
  emits: ["tap", "love"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    const slid = useWeftLoop("var(--weft-duration-spring)", "once", 0, 0, () => props.intro);
    const popped = useWeftLoop("var(--weft-duration-spring)", "once", 0, 0, () => slid.value > 0.9);
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", _hoisted_3, [
            _createVNode(Tappable, {
              label: props.labelFirst,
              style: _normalizeStyle({
                flex: "1 1 0%",
                "min-width": "0",
                height: "100%",
                transform: `translate(${props.intro ? (_unref(slid) - 1) * 420 : 0}px, 0px)`
              }),
              onTap: _cache[0] || (_cache[0] = ($event) => emit("tap", 1)),
              onDoubleTap: _cache[1] || (_cache[1] = ($event) => emit("love", 1))
            }, {
              default: _withCtx(() => [
                _renderSlot(_ctx.$slots, "first")
              ]),
              _: 3
            }, 8, ["label", "style"]),
            props.count === 2 || props.count === 4 ? (_openBlock(), _createBlock(Tappable, {
              key: 0,
              label: props.labelSecond,
              style: _normalizeStyle({
                flex: "1 1 0%",
                "min-width": "0",
                height: "100%",
                transform: `translate(${props.intro ? (1 - _unref(slid)) * 420 : 0}px, 0px)`
              }),
              onTap: _cache[2] || (_cache[2] = ($event) => emit("tap", 2)),
              onDoubleTap: _cache[3] || (_cache[3] = ($event) => emit("love", 2))
            }, {
              default: _withCtx(() => [
                _renderSlot(_ctx.$slots, "second")
              ]),
              _: 3
            }, 8, ["label", "style"])) : _createCommentVNode("v-if", true),
            props.count === 3 ? (_openBlock(), _createElementBlock("div", {
              key: 1,
              class: "weft-vstack",
              style: _normalizeStyle({
                gap: "var(--weft-space-hair)",
                flex: "1 1 0%",
                "min-width": "0",
                height: "100%",
                transform: `translate(${props.intro ? (1 - _unref(slid)) * 420 : 0}px, 0px)`,
                "justify-content": "center"
              })
            }, [
              _createVNode(Tappable, {
                label: props.labelSecond,
                style: { width: "100%", flex: "1 1 0%", "min-height": "0" },
                onTap: _cache[4] || (_cache[4] = ($event) => emit("tap", 2)),
                onDoubleTap: _cache[5] || (_cache[5] = ($event) => emit("love", 2))
              }, {
                default: _withCtx(() => [
                  _renderSlot(_ctx.$slots, "second")
                ]),
                _: 3
              }, 8, ["label"]),
              _createVNode(Tappable, {
                label: props.labelThird,
                style: { width: "100%", flex: "1 1 0%", "min-height": "0" },
                onTap: _cache[6] || (_cache[6] = ($event) => emit("tap", 3)),
                onDoubleTap: _cache[7] || (_cache[7] = ($event) => emit("love", 3))
              }, {
                default: _withCtx(() => [
                  _renderSlot(_ctx.$slots, "third")
                ]),
                _: 3
              }, 8, ["label"])
            ], 4)) : _createCommentVNode("v-if", true)
          ]),
          props.count === 4 ? (_openBlock(), _createElementBlock("div", _hoisted_4, [
            _createVNode(Tappable, {
              label: props.labelThird,
              style: _normalizeStyle({
                flex: "1 1 0%",
                "min-width": "0",
                height: "100%",
                transform: `translate(${props.intro ? (_unref(slid) - 1) * 420 : 0}px, 0px)`
              }),
              onTap: _cache[8] || (_cache[8] = ($event) => emit("tap", 3)),
              onDoubleTap: _cache[9] || (_cache[9] = ($event) => emit("love", 3))
            }, {
              default: _withCtx(() => [
                _renderSlot(_ctx.$slots, "third")
              ]),
              _: 3
            }, 8, ["label", "style"]),
            _createVNode(Tappable, {
              label: props.labelFourth,
              style: _normalizeStyle({
                flex: "1 1 0%",
                "min-width": "0",
                height: "100%",
                transform: `translate(${props.intro ? (1 - _unref(slid)) * 420 : 0}px, 0px)`
              }),
              onTap: _cache[10] || (_cache[10] = ($event) => emit("tap", 4)),
              onDoubleTap: _cache[11] || (_cache[11] = ($event) => emit("love", 4))
            }, {
              default: _withCtx(() => [
                _renderSlot(_ctx.$slots, "fourth")
              ]),
              _: 3
            }, 8, ["label", "style"])
          ])) : _createCommentVNode("v-if", true)
        ]),
        props.intro ? (_openBlock(), _createElementBlock("span", {
          key: 0,
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-title)",
            "font-weight": 800,
            color: "var(--weft-color-ink)",
            width: "60px",
            height: "60px",
            background: "var(--weft-color-onMedia)",
            "border-radius": "var(--weft-radius-pill)",
            transform: `scale(${0.2 + _unref(popped) * 0.8})`,
            opacity: _unref(popped),
            "text-align": "center",
            "align-content": "center"
          }),
          "aria-hidden": "true"
        }, _toDisplayString(props.vsWord), 5)) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
