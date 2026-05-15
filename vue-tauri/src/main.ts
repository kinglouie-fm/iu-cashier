import { createApp } from "vue";
import router from "./router";
import App from "./App.vue";
import "bootstrap/dist/css/bootstrap.min.css";
import "bootstrap/dist/js/bootstrap.bundle.min.js";
import "bootstrap/dist/js/bootstrap.bundle.js";
import "@popperjs/core/dist/umd/popper.min.js";
import Antd from "ant-design-vue";
import "/src/assets/global.css";
import { startBackupScheduler } from "./backupScheduler";

createApp(App).use(router).use(Antd).mount("#app");
startBackupScheduler();
