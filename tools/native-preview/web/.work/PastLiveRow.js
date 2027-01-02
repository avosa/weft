import { defineComponent as _defineComponent } from "vue";
import { openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, createElementBlock as _createElementBlock, createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, renderSlot as _renderSlot } from "vue";
const _hoisted_1 = {
  class: "weft-past-live-row weft-vstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", height: "56px", width: "100%", "justify-content": "center" }
};
const _hoisted_4 = { class: "weft-zstack" };
const _hoisted_5 = ["src"];
const _hoisted_6 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_7 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  }
};
const _hoisted_8 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)" }
};
const _hoisted_9 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_10 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-fgMuted)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_11 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 600,
    color: "var(--weft-color-accent)",
    "--weft-line-limit": 1
  }
};
const _hoisted_12 = {
  class: "weft-vstack",
  style: { "align-items": "flex-end", gap: "var(--weft-space-none)" }
};
const _hoisted_13 = {
  key: 1,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)" }
};
const _hoisted_14 = {
  key: 0,
  class: "weft-scroll weft-scroll-across"
};
const _hoisted_15 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
import CountMark from "./CountMark.js";
const WeftPersonFace = { name: "WeftPersonFace", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "PastLiveRow",
  props: {
    title: { type: String, required: true },
    when: { type: String, required: true },
    length: { type: String, required: true },
    viewers: { type: String, required: false, default: "" },
    hearts: { type: String, required: false, default: "" },
    coins: { type: String, required: false, default: "" },
    hasReplay: { type: Boolean, required: false, default: false },
    coverUrl: { type: String, required: false, default: "" },
    topic: { type: String, required: false, default: "" },
    keptLabel: { type: String, required: false, default: "" },
    hasChapters: { type: Boolean, required: false, default: false },
    label: { type: String, required: true }
  },
  emits: ["open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("open")),
          style: { width: "100%" },
          "aria-label": props.label
        }, [
          _createElementVNode("div", _hoisted_3, [
            _createElementVNode("div", _hoisted_4, [
              props.coverUrl.length === 0 ? (_openBlock(), _createBlock(WeftPersonFace, {
                key: 0,
                name: props.title,
                size: 44
              }, null, 8, ["name"])) : (_openBlock(), _createElementBlock("img", {
                key: 1,
                class: "weft-image",
                src: props.coverUrl,
                style: {
                  "object-fit": "cover",
                  width: "44px",
                  height: "44px",
                  "border-radius": "var(--weft-radius-md)"
                },
                "aria-hidden": "true"
              }, null, 8, _hoisted_5)),
              _createVNode(Icon, {
                name: props.hasReplay ? "play" : "video-off",
                tint: "var(--weft-color-onMedia)",
                size: 13
              }, null, 8, ["name"])
            ]),
            _createElementVNode("div", _hoisted_6, [
              _createElementVNode("span", _hoisted_7, _toDisplayString(props.title), 1),
              _createElementVNode("div", _hoisted_8, [
                _createElementVNode("span", _hoisted_9, _toDisplayString(props.when), 1),
                _createElementVNode("span", _hoisted_10, _toDisplayString(props.length), 1),
                !(props.topic.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_11, _toDisplayString(props.topic), 1)) : _createCommentVNode("v-if", true)
              ])
            ]),
            _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            _createElementVNode("div", _hoisted_12, [
              _createVNode(CountMark, {
                mark: "eye",
                value: props.viewers
              }, null, 8, ["value"]),
              _createVNode(CountMark, {
                mark: "heart-fill",
                value: props.hearts,
                tint: "var(--weft-color-coral)"
              }, null, 8, ["value"]),
              !(props.coins.length === 0) ? (_openBlock(), _createBlock(CountMark, {
                key: 0,
                mark: "gift",
                value: props.coins,
                tint: "var(--weft-color-warning)"
              }, null, 8, ["value"])) : _createCommentVNode("v-if", true),
              !(props.keptLabel.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_13, _toDisplayString(props.keptLabel), 1)) : _createCommentVNode("v-if", true)
            ])
          ])
        ], 8, _hoisted_2),
        props.hasChapters ? (_openBlock(), _createElementBlock("div", _hoisted_14, [
          _createElementVNode("div", _hoisted_15, [
            _renderSlot(_ctx.$slots, "default")
          ])
        ])) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
