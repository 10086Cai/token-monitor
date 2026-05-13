import { createRouter, createWebHashHistory } from "vue-router";
import Dashboard from "../components/Dashboard.vue";
import Settings from "../components/Settings.vue";
import AccountDetail from "../components/AccountDetail.vue";
import CostDetail from "../components/CostDetail.vue";

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: "/", name: "dashboard", component: Dashboard },
    { path: "/settings", name: "settings", component: Settings },
    { path: "/account/:id", name: "account-detail", component: AccountDetail },
    { path: "/account/:id/cost-detail", name: "cost-detail", component: CostDetail },
  ],
});

export default router;
