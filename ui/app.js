// 等待 Tauri API 加载
let invoke;
let ElMessage;

// 初始化
document.addEventListener('DOMContentLoaded', async () => {
    console.log('DOM加载完成');

    // 等待 Tauri API 加载
    while (!window.__TAURI__) {
        console.log('等待 Tauri API...');
        await new Promise(resolve => setTimeout(resolve, 100));
    }

    // 获取 invoke 函数
    if (window.__TAURI__?.core?.invoke) {
        invoke = window.__TAURI__.core.invoke;
        console.log('Tauri API 加载成功');
    } else if (window.__TAURI__?.tauri?.invoke) {
        invoke = window.__TAURI__.tauri.invoke;
        console.log('Tauri API 加载成功 (旧版)');
    } else {
        console.error('无法找到 Tauri invoke 函数');
        showMessage('应用初始化失败，请重启应用', 'error');
        return;
    }

    // 获取 Element Plus 消息组件
    if (window.ElementPlus) {
        ElMessage = window.ElementPlus.ElMessage;
    }

    // 页面元素
    window.loginPage = document.getElementById('login-page');
    window.mainPage = document.getElementById('main-page');
    window.configPage = document.getElementById('config-page');

    // 状态更新定时器
    window.statusUpdateTimer = null;

    // 心跳翻转定时器
    window.heartbeatTimer = null;

    // 心跳超时检查定时器
    window.heartbeatCheckTimer = null;

    // 断开连接的PLC ID列表
    window.disconnectedPlcs = new Set();

    checkLoginStatus();
    setupEventListeners();
});

// 显示消息提示
function showMessage(message, type = 'info') {
    if (ElMessage) {
        ElMessage({
            message: message,
            type: type,
            duration: 3000,
            showClose: true,
            customClass: 'custom-message'
        });
    } else {
        alert(message);
    }
}

// 显示确认对话框
function showConfirm(message) {
    return confirm(message);
}

// 检查登录状态
async function checkLoginStatus() {
    try {
        const isLoggedIn = await invoke('check_login');
        if (isLoggedIn) {
            showMainPage();
        } else {
            showLoginPage();
        }
    } catch (error) {
        console.error('检查登录状态失败:', error);
        showLoginPage();
    }
}

// 设置事件监听器
function setupEventListeners() {
    // 登录
    document.getElementById('login-btn').addEventListener('click', handleLogin);
    document.getElementById('password').addEventListener('keypress', (e) => {
        if (e.key === 'Enter') handleLogin();
    });

    // 退出登录
    document.getElementById('logout-btn').addEventListener('click', handleLogout);

    // 配置按钮
    document.getElementById('config-btn').addEventListener('click', showConfigPage);
    document.getElementById('back-btn').addEventListener('click', showMainPage);

    // 配置页标签切换
    document.querySelectorAll('.tab-btn').forEach(btn => {
        btn.addEventListener('click', () => switchTab(btn.dataset.tab));
    });

    // PLC配置
    document.getElementById('add-plc-btn').addEventListener('click', () => showPlcDialog());
    document.getElementById('save-plc-btn').addEventListener('click', savePlcConfig);
    document.getElementById('test-plc-btn').addEventListener('click', testPlcConnection);

    // SQL Server配置
    document.getElementById('add-sqlserver-btn').addEventListener('click', () => showSqlServerDialog());
    document.getElementById('save-sqlserver-btn').addEventListener('click', saveSqlServerConfig);
    document.getElementById('test-sqlserver-btn').addEventListener('click', testSqlServerConnection);

    // 修改密码
    document.getElementById('change-password-btn').addEventListener('click', handleChangePassword);

    // 分页控制
    const pageSizeSelect = document.getElementById('page-size-select');
    if (pageSizeSelect) {
        pageSizeSelect.addEventListener('change', onPageSizeChange);
    }

    // 业务类型切换
    const businessTypeSelect = document.getElementById('business-type-select');
    if (businessTypeSelect) {
        businessTypeSelect.addEventListener('change', onBusinessTypeChange);
    }

    // PLC业务类型选择变化
    const plcBusinessTypeSelect = document.getElementById('plc-business-type');
    if (plcBusinessTypeSelect) {
        plcBusinessTypeSelect.addEventListener('change', onPlcBusinessTypeChange);
    }

    // 模态对话框关闭
    document.querySelectorAll('.close, .cancel-btn').forEach(el => {
        el.addEventListener('click', closeAllModals);
    });

    // 点击模态对话框外部关闭
    window.addEventListener('click', (e) => {
        if (e.target.classList.contains('modal')) {
            closeAllModals();
        }
    });
}

// 登录处理
async function handleLogin() {
    console.log('handleLogin 被调用');
    const username = document.getElementById('username').value;
    const password = document.getElementById('password').value;
    const errorEl = document.getElementById('login-error');

    console.log('用户名:', username, '密码长度:', password.length);

    if (!username || !password) {
        errorEl.textContent = '请输入用户名和密码';
        return;
    }

    try {
        console.log('调用 invoke login...');
        const response = await invoke('login', {
            request: { username, password }
        });

        console.log('登录响应:', response);

        if (response.success) {
            errorEl.textContent = '';
            showMainPage();
        } else {
            errorEl.textContent = response.message;
        }
    } catch (error) {
        console.error('登录错误:', error);
        errorEl.textContent = '登录失败: ' + error;
    }
}

// 退出登录
async function handleLogout() {
    try {
        await invoke('logout');
        showLoginPage();
    } catch (error) {
        console.error('退出登录失败:', error);
    }
}

// 显示登录页面
function showLoginPage() {
    loginPage.classList.add('active');
    mainPage.classList.remove('active');
    configPage.classList.remove('active');
    stopStatusUpdate();
    stopHeartbeatMonitor();
    document.getElementById('password').value = '';
}

// 显示主页面
function showMainPage() {
    loginPage.classList.remove('active');
    mainPage.classList.add('active');
    configPage.classList.remove('active');
    loadConnectionStatus();
    startStatusUpdate();
    startHeartbeatMonitor();
}

// 显示配置页面
async function showConfigPage() {
    mainPage.classList.remove('active');
    configPage.classList.add('active');
    await loadPlcConfigs();
    await loadSqlServerConfigs();
}

// 切换标签
function switchTab(tabId) {
    document.querySelectorAll('.tab-btn').forEach(btn => {
        btn.classList.toggle('active', btn.dataset.tab === tabId);
    });
    document.querySelectorAll('.tab-content').forEach(content => {
        content.classList.toggle('active', content.id === tabId);
    });
}

// 加载连接状态
async function loadConnectionStatus() {
    try {
        const status = await invoke('get_connection_status');
        renderConnectionStatus(status);
    } catch (error) {
        console.error('加载连接状态失败:', error);
    }
}

// 渲染连接状态
function renderConnectionStatus(status) {
    const grid = document.getElementById('status-grid');
    grid.innerHTML = '';

    // PLC状态卡片
    status.plc_statuses.forEach(([id, name, connectionStatus]) => {
        let statusType, statusText, errorMsg = '';

        if (typeof connectionStatus === 'object' && connectionStatus.Error) {
            statusType = 'error';
            statusText = '连接错误';
            errorMsg = connectionStatus.Error;
        } else if (connectionStatus === 'Connected') {
            statusType = 'connected';
            statusText = '已连接';
        } else {
            statusType = 'disconnected';
            statusText = '未连接';
        }

        const card = createStatusCard('PLC', id, name, statusType, statusText, errorMsg, 'plc');
        grid.appendChild(card);
    });

    // SQL Server状态卡片
    status.sqlserver_statuses.forEach(([id, name, connectionStatus]) => {
        let statusType, statusText, errorMsg = '';

        if (typeof connectionStatus === 'object' && connectionStatus.Error) {
            statusType = 'error';
            statusText = '连接错误';
            errorMsg = connectionStatus.Error;
        } else if (connectionStatus === 'Connected') {
            statusType = 'connected';
            statusText = '已连接';
        } else {
            statusType = 'disconnected';
            statusText = '未连接';
        }

        const card = createStatusCard('Database', id, name, statusType, statusText, errorMsg, 'sqlserver');
        grid.appendChild(card);
    });
}

// 创建状态卡片
function createStatusCard(type, id, name, statusType, statusText, errorMsg, category) {
    const card = document.createElement('div');
    card.className = `status-card ${statusType}`;
    card.setAttribute('data-plc-id', id);

    let errorHtml = '';
    if (errorMsg) {
        errorHtml = `<div class="error-detail">${errorMsg}</div>`;
    }

    card.innerHTML = `
        <h3>${type}: ${name}</h3>
        <div class="status-indicator">
            <div class="status-dot ${statusType}" id="status-dot-${id}"></div>
            <span>${statusText}</span>
        </div>
        ${errorHtml}
        <div class="actions">
            ${statusType === 'connected' ?
                `<button class="btn" onclick="${category === 'plc' ? 'disconnectPlc' : 'disconnectSqlServer'}(${id})">断开</button>` :
                `<button class="btn-primary" onclick="${category === 'plc' ? 'connectPlc' : 'connectSqlServer'}(${id})">连接</button>`
            }
        </div>
    `;
    return card;
}

// 连接PLC
async function connectPlc(id) {
    try {
        const result = await invoke('connect_plc', { id });
        showMessage(result, 'success');
        await loadConnectionStatus();

        // 自动启动业务处理器（如果配置了业务类型）
        await autoStartBusinessHandler(id);
    } catch (error) {
        showMessage('连接失败: ' + error, 'error');
    }
}

// 断开PLC
async function disconnectPlc(id) {
    try {
        // 先停止业务处理器
        await stopBusinessHandler(id);

        const result = await invoke('disconnect_plc', { id });
        showMessage(result, 'success');
        await loadConnectionStatus();
    } catch (error) {
        showMessage('断开失败: ' + error, 'error');
    }
}

// 连接SQL Server
async function connectSqlServer(id) {
    try {
        const result = await invoke('connect_sqlserver', { id });
        showMessage(result, 'success');
        await loadConnectionStatus();

        // SQL Server连接成功后，检查是否有已连接的PLC需要启动业务处理器
        await startBusinessHandlersForConnectedPlcs(id);
    } catch (error) {
        showMessage('连接失败: ' + error, 'error');
    }
}

// 断开SQL Server
async function disconnectSqlServer(id) {
    try {
        const result = await invoke('disconnect_sqlserver', { id });
        showMessage(result, 'success');
        await loadConnectionStatus();
    } catch (error) {
        showMessage('断开失败: ' + error, 'error');
    }
}

// 分页状态
window.monitorPagination = {
    currentPage: 1,
    pageSize: 20,
    totalCount: 0,
    totalPages: 0
};

// 当前选择的业务类型
window.currentBusinessType = 'Gluing';

// 业务类型切换事件处理
function onBusinessTypeChange() {
    const select = document.getElementById('business-type-select');
    window.currentBusinessType = select.value;

    // 切换表格显示
    const gluingTable = document.getElementById('gluing-data-table');
    const wiringTable = document.getElementById('wiring-data-table');

    if (window.currentBusinessType === 'Gluing') {
        gluingTable.style.display = 'table';
        wiringTable.style.display = 'none';
    } else {
        gluingTable.style.display = 'none';
        wiringTable.style.display = 'table';
    }

    // 重置分页并加载数据
    window.monitorPagination.currentPage = 1;
    loadMonitorData();
}

// PLC业务类型选择变化事件处理
function onPlcBusinessTypeChange() {
    const businessType = document.getElementById('plc-business-type').value;
    const wiringConfigSection = document.getElementById('wiring-config-section');

    if (businessType === 'Wiring') {
        wiringConfigSection.style.display = 'block';
    } else {
        wiringConfigSection.style.display = 'none';
    }
}

// 加载监控数据
async function loadMonitorData() {
    if (window.currentBusinessType === 'Gluing') {
        await loadGluingData();
    } else {
        await loadWiringData();
    }
}

// 加载涂胶业务监控数据
async function loadGluingData() {
    try {
        const { currentPage, pageSize } = window.monitorPagination;
        const offset = (currentPage - 1) * pageSize;

        // 获取总数和当前页数据
        const [totalCount, logs] = await Promise.all([
            invoke('get_gluing_logs_count'),
            invoke('get_gluing_logs', { limit: pageSize, offset: offset })
        ]);

        // 更新分页信息
        window.monitorPagination.totalCount = totalCount;
        window.monitorPagination.totalPages = Math.ceil(totalCount / pageSize);

        const tbody = document.getElementById('gluing-data-tbody');

        if (!logs || logs.length === 0) {
            tbody.innerHTML = '<tr><td colspan="6" style="text-align: center; color: #999;">暂无数据</td></tr>';
            updatePaginationControls();
            return;
        }

        tbody.innerHTML = logs.map(log => {
            // 格式化结果显示
            let resultClass = '';
            let resultText = '';
            if (log.result === 1) {
                resultClass = 'result-ok';
                resultText = 'OK';
            } else if (log.result === 2) {
                resultClass = 'result-ng';
                resultText = 'NG';
            } else {
                resultClass = 'result-error';
                resultText = '异常';
            }

            return `
                <tr>
                    <td>${log.operation_time}</td>
                    <td>${log.dev_id}</td>
                    <td>${log.barcode}</td>
                    <td>${log.weight.toFixed(2)}</td>
                    <td class="${resultClass}">${resultText}</td>
                    <td class="${log.success ? 'status-success' : 'status-failed'}">${log.success ? '成功' : '失败'}</td>
                </tr>
            `;
        }).join('');

        updatePaginationControls();
    } catch (error) {
        console.error('加载涂胶监控数据失败:', error);
    }
}

// 加载布线业务监控数据
async function loadWiringData() {
    try {
        const { currentPage, pageSize } = window.monitorPagination;
        const offset = (currentPage - 1) * pageSize;

        // 获取总数和当前页数据
        const [totalCount, logs] = await Promise.all([
            invoke('get_wiring_logs_count'),
            invoke('get_wiring_logs', { limit: pageSize, offset: offset })
        ]);

        // 更新分页信息
        window.monitorPagination.totalCount = totalCount;
        window.monitorPagination.totalPages = Math.ceil(totalCount / pageSize);

        const tbody = document.getElementById('wiring-data-tbody');

        if (!logs || logs.length === 0) {
            tbody.innerHTML = '<tr><td colspan="5" style="text-align: center; color: #999;">暂无数据</td></tr>';
            updatePaginationControls();
            return;
        }

        tbody.innerHTML = logs.map(log => {
            return `
                <tr>
                    <td>${log.operation_time}</td>
                    <td>${log.dev_id}</td>
                    <td>${log.barcode}</td>
                    <td>${log.pokayoka_code}</td>
                    <td class="${log.success ? 'status-success' : 'status-failed'}">${log.success ? '成功' : '失败'}</td>
                </tr>
            `;
        }).join('');

        updatePaginationControls();
    } catch (error) {
        console.error('加载布线监控数据失败:', error);
    }
}

// 更新分页控制
function updatePaginationControls() {
    const { currentPage, totalPages, totalCount, pageSize } = window.monitorPagination;

    // 更新信息文本
    document.getElementById('pagination-info-text').textContent = `共 ${totalCount} 条`;
    document.getElementById('current-page-text').textContent = `第 ${currentPage} / ${totalPages || 1} 页`;

    // 更新按钮状态
    document.getElementById('first-page-btn').disabled = currentPage === 1;
    document.getElementById('prev-page-btn').disabled = currentPage === 1;
    document.getElementById('next-page-btn').disabled = currentPage >= totalPages || totalPages === 0;
    document.getElementById('last-page-btn').disabled = currentPage >= totalPages || totalPages === 0;
}

// 分页导航函数
function goToFirstPage() {
    window.monitorPagination.currentPage = 1;
    loadMonitorData();
}

function goToPrevPage() {
    if (window.monitorPagination.currentPage > 1) {
        window.monitorPagination.currentPage--;
        loadMonitorData();
    }
}

function goToNextPage() {
    if (window.monitorPagination.currentPage < window.monitorPagination.totalPages) {
        window.monitorPagination.currentPage++;
        loadMonitorData();
    }
}

function goToLastPage() {
    window.monitorPagination.currentPage = window.monitorPagination.totalPages;
    loadMonitorData();
}

// 页面大小变化处理
function onPageSizeChange() {
    const select = document.getElementById('page-size-select');
    window.monitorPagination.pageSize = parseInt(select.value);
    window.monitorPagination.currentPage = 1; // 重置到第一页
    loadMonitorData();
}

// 开始状态更新
function startStatusUpdate() {
    stopStatusUpdate();
    loadMonitorData(); // 立即加载一次监控数据
    statusUpdateTimer = setInterval(() => {
        loadConnectionStatus();
        loadMonitorData();
    }, 2000); // 每2秒更新
}

// 停止状态更新
function stopStatusUpdate() {
    if (statusUpdateTimer) {
        clearInterval(statusUpdateTimer);
        statusUpdateTimer = null;
    }
}

// 加载PLC配置
async function loadPlcConfigs() {
    try {
        const configs = await invoke('get_plc_configs');
        renderPlcConfigs(configs);
    } catch (error) {
        console.error('加载PLC配置失败:', error);
    }
}

// 渲染PLC配置
function renderPlcConfigs(configs) {
    const list = document.getElementById('plc-list');
    list.innerHTML = '';

    if (configs.length === 0) {
        list.innerHTML = '<p style="text-align: center; color: #999;">暂无配置</p>';
        return;
    }

    configs.forEach(config => {
        const item = document.createElement('div');
        item.className = 'config-item';

        // 业务类型显示
        let businessTypeText = '未配置';
        if (config.business_type === 'Gluing') {
            businessTypeText = '涂胶';
        } else if (config.business_type === 'Wiring') {
            businessTypeText = '布线';
            if (config.is_barcode_sender) {
                businessTypeText += ' (发送条码)';
            } else {
                businessTypeText += ' (接收防错码)';
            }
        }

        item.innerHTML = `
            <div class="config-item-info">
                <h3>${config.name}</h3>
                <p>IP: ${config.ip}</p>
                <p>Rack: ${config.rack}, Slot: ${config.slot}</p>
                <p>业务类型: ${businessTypeText}</p>
                <p>心跳: ${config.heartbeat_db > 0 ? `DB${config.heartbeat_db}.DBX${config.heartbeat_byte}.${config.heartbeat_bit}` : '未配置'}</p>
                <p>状态: ${config.enabled ? '启用' : '禁用'}</p>
            </div>
            <div class="config-item-actions">
                <button class="btn" onclick="editPlcConfig(${config.id})">编辑</button>
                <button class="btn" onclick="deletePlcConfig(${config.id})">删除</button>
            </div>
        `;
        list.appendChild(item);
    });
}

// 编辑PLC配置
async function editPlcConfig(id) {
    try {
        const configs = await invoke('get_plc_configs');
        const config = configs.find(c => c.id === id);
        if (config) {
            showPlcDialog(config);
        }
    } catch (error) {
        showMessage('加载配置失败: ' + error, 'error');
    }
}

// 删除PLC配置
async function deletePlcConfig(id) {
    if (!showConfirm('确定要删除此配置吗？')) return;

    try {
        await invoke('delete_plc_config', { id });
        showMessage('删除成功', 'success');
        await loadPlcConfigs();
    } catch (error) {
        showMessage('删除失败: ' + error, 'error');
    }
}

// 测试PLC连接
async function testPlcConnection() {
    const config = {
        id: 0,
        name: 'test',
        ip: document.getElementById('plc-ip').value,
        rack: parseInt(document.getElementById('plc-rack').value),
        slot: parseInt(document.getElementById('plc-slot').value),
        enabled: true
    };

    if (!config.ip) {
        showMessage('请填写IP地址', 'warning');
        return;
    }

    try {
        const result = await invoke('test_plc_connection', { config });
        showMessage(result, 'success');
    } catch (error) {
        showMessage('测试失败: ' + error, 'error');
    }
}

// SQL Server配置相关函数（类似PLC配置）
async function loadSqlServerConfigs() {
    try {
        const configs = await invoke('get_sqlserver_configs');
        renderSqlServerConfigs(configs);
    } catch (error) {
        console.error('加载SQL Server配置失败:', error);
    }
}

function renderSqlServerConfigs(configs) {
    const list = document.getElementById('sqlserver-list');
    list.innerHTML = '';

    if (configs.length === 0) {
        list.innerHTML = '<p style="text-align: center; color: #999;">暂无配置</p>';
        return;
    }

    configs.forEach(config => {
        const item = document.createElement('div');
        item.className = 'config-item';
        item.innerHTML = `
            <div class="config-item-info">
                <h3>${config.name}</h3>
                <p>服务器: ${config.host}:${config.port}</p>
                <p>数据库: ${config.database}</p>
                <p>用户: ${config.username}</p>
                <p>状态: ${config.enabled ? '启用' : '禁用'}</p>
            </div>
            <div class="config-item-actions">
                <button class="btn" onclick="editSqlServerConfig(${config.id})">编辑</button>
                <button class="btn" onclick="deleteSqlServerConfig(${config.id})">删除</button>
            </div>
        `;
        list.appendChild(item);
    });
}

function showSqlServerDialog(config = null) {
    const dialog = document.getElementById('sqlserver-dialog');
    const title = document.getElementById('sqlserver-dialog-title');

    if (config) {
        title.textContent = '编辑SQL Server配置';
        document.getElementById('sqlserver-id').value = config.id;
        document.getElementById('sqlserver-name').value = config.name;
        document.getElementById('sqlserver-host').value = config.host;
        document.getElementById('sqlserver-port').value = config.port;
        document.getElementById('sqlserver-database').value = config.database;
        document.getElementById('sqlserver-username').value = config.username;
        document.getElementById('sqlserver-password').value = config.password;
        document.getElementById('sqlserver-enabled').checked = config.enabled;
    } else {
        title.textContent = '添加SQL Server配置';
        document.getElementById('sqlserver-id').value = '0';
        document.getElementById('sqlserver-name').value = '';
        document.getElementById('sqlserver-host').value = '';
        document.getElementById('sqlserver-port').value = '1433';
        document.getElementById('sqlserver-database').value = '';
        document.getElementById('sqlserver-username').value = '';
        document.getElementById('sqlserver-password').value = '';
        document.getElementById('sqlserver-enabled').checked = true;
    }

    dialog.classList.add('active');
}

async function editSqlServerConfig(id) {
    try {
        const configs = await invoke('get_sqlserver_configs');
        const config = configs.find(c => c.id === id);
        if (config) {
            showSqlServerDialog(config);
        }
    } catch (error) {
        showMessage('加载配置失败: ' + error, 'error');
    }
}

async function saveSqlServerConfig() {
    const config = {
        id: parseInt(document.getElementById('sqlserver-id').value),
        name: document.getElementById('sqlserver-name').value,
        host: document.getElementById('sqlserver-host').value,
        port: parseInt(document.getElementById('sqlserver-port').value),
        database: document.getElementById('sqlserver-database').value,
        username: document.getElementById('sqlserver-username').value,
        password: document.getElementById('sqlserver-password').value,
        enabled: document.getElementById('sqlserver-enabled').checked
    };

    if (!config.name || !config.host || !config.database) {
        showMessage('请填写必填字段', 'warning');
        return;
    }

    try {
        await invoke('save_sqlserver_config', { config });
        showMessage('保存成功', 'success');
        closeAllModals();
        await loadSqlServerConfigs();
    } catch (error) {
        showMessage('保存失败: ' + error, 'error');
    }
}

async function deleteSqlServerConfig(id) {
    if (!showConfirm('确定要删除此配置吗？')) return;

    try {
        await invoke('delete_sqlserver_config', { id });
        showMessage('删除成功', 'success');
        await loadSqlServerConfigs();
    } catch (error) {
        showMessage('删除失败: ' + error, 'error');
    }
}

async function testSqlServerConnection() {
    const config = {
        id: 0,
        name: 'test',
        host: document.getElementById('sqlserver-host').value,
        port: parseInt(document.getElementById('sqlserver-port').value),
        database: document.getElementById('sqlserver-database').value,
        username: document.getElementById('sqlserver-username').value,
        password: document.getElementById('sqlserver-password').value,
        enabled: true
    };

    if (!config.host || !config.database || !config.username) {
        showMessage('请填写必填字段', 'warning');
        return;
    }

    try {
        const result = await invoke('test_sqlserver_connection', { config });
        showMessage(result, 'success');
    } catch (error) {
        showMessage('测试失败: ' + error, 'error');
    }
}

// 修改密码
async function handleChangePassword() {
    const newPassword = document.getElementById('new-password').value;
    const confirmPassword = document.getElementById('confirm-password').value;
    const messageEl = document.getElementById('password-message');

    if (!newPassword || !confirmPassword) {
        messageEl.textContent = '请填写新密码';
        messageEl.className = 'message error';
        return;
    }

    if (newPassword !== confirmPassword) {
        messageEl.textContent = '两次输入的密码不一致';
        messageEl.className = 'message error';
        return;
    }

    try {
        const result = await invoke('change_password', {
            username: 'admin',
            newPassword: newPassword
        });
        messageEl.textContent = result;
        messageEl.className = 'message success';
        document.getElementById('new-password').value = '';
        document.getElementById('confirm-password').value = '';
    } catch (error) {
        messageEl.textContent = '修改失败: ' + error;
        messageEl.className = 'message error';
    }
}

// 关闭所有模态对话框
function closeAllModals() {
    document.querySelectorAll('.modal').forEach(modal => {
        modal.classList.remove('active');
    });
}

// 心跳监控相关功能

// 开始心跳监控
function startHeartbeatMonitor() {
    stopHeartbeatMonitor();

    // 每9秒翻转一次心跳
    heartbeatTimer = setInterval(async () => {
        await toggleAllHeartbeats();
    }, 9000);

    // 每3秒检查一次心跳超时
    heartbeatCheckTimer = setInterval(async () => {
        await checkHeartbeatTimeouts();
    }, 3000);
}

// 停止心跳监控
function stopHeartbeatMonitor() {
    if (heartbeatTimer) {
        clearInterval(heartbeatTimer);
        heartbeatTimer = null;
    }
    if (heartbeatCheckTimer) {
        clearInterval(heartbeatCheckTimer);
        heartbeatCheckTimer = null;
    }
}

// 翻转所有已连接PLC的心跳
async function toggleAllHeartbeats() {
    try {
        const status = await invoke('get_connection_status');

        for (const [id, name, connectionStatus] of status.plc_statuses) {
            if (connectionStatus === 'Connected') {
                try {
                    await invoke('toggle_heartbeat', { id });
                } catch (error) {
                    console.error(`PLC ${name} 心跳翻转失败:`, error);
                }
            }
        }
    } catch (error) {
        console.error('获取连接状态失败:', error);
    }
}

// 检查心跳超时
async function checkHeartbeatTimeouts() {
    try {
        const timeoutPlcs = await invoke('check_heartbeat_timeout');

        if (timeoutPlcs && timeoutPlcs.length > 0) {
            // 获取PLC配置以显示名称
            const configs = await invoke('get_plc_configs');

            for (const id of timeoutPlcs) {
                if (!disconnectedPlcs.has(id)) {
                    disconnectedPlcs.add(id);
                    const config = configs.find(c => c.id === id);
                    if (config) {
                        showDisconnectAlert(id, config.name);
                        startBlinkingLight(id);
                    }
                }
            }

            // 刷新连接状态显示
            await loadConnectionStatus();
        }
    } catch (error) {
        console.error('检查心跳超时失败:', error);
    }
}

// 显示断开连接警告弹窗
function showDisconnectAlert(plcId, plcName) {
    const dialog = document.getElementById('disconnect-alert-dialog');
    const alertList = document.getElementById('disconnect-alert-list');

    // 添加警告项
    const alertItem = document.createElement('div');
    alertItem.className = 'alert-item';
    alertItem.setAttribute('data-plc-id', plcId);
    alertItem.innerHTML = `
        <h3>PLC: ${plcName}</h3>
        <p>连接已断开，请检查网络连接和设备状态</p>
        <p style="font-size: 12px; color: #999;">时间: ${new Date().toLocaleString()}</p>
    `;

    alertList.appendChild(alertItem);
    dialog.classList.add('active');
}

// 关闭断开连接警告
function closeDisconnectAlert() {
    const dialog = document.getElementById('disconnect-alert-dialog');
    dialog.classList.remove('active');
    // 不清空disconnectedPlcs，保持红灯闪烁
}

// 开始闪烁红灯
function startBlinkingLight(plcId) {
    const dotElement = document.getElementById(`status-dot-${plcId}`);
    if (dotElement) {
        dotElement.classList.add('blinking');
    }
}

// 停止闪烁红灯
function stopBlinkingLight(plcId) {
    const dotElement = document.getElementById(`status-dot-${plcId}`);
    if (dotElement) {
        dotElement.classList.remove('blinking');
    }
    disconnectedPlcs.delete(plcId);
}

// 保存PLC配置时，更新心跳字段
async function savePlcConfig() {
    const businessType = document.getElementById('plc-business-type').value || null;

    const config = {
        id: parseInt(document.getElementById('plc-id').value),
        name: document.getElementById('plc-name').value,
        ip: document.getElementById('plc-ip').value,
        rack: parseInt(document.getElementById('plc-rack').value),
        slot: parseInt(document.getElementById('plc-slot').value),
        enabled: document.getElementById('plc-enabled').checked,
        heartbeat_db: parseInt(document.getElementById('plc-heartbeat-db').value),
        heartbeat_byte: parseInt(document.getElementById('plc-heartbeat-byte').value),
        heartbeat_bit: parseInt(document.getElementById('plc-heartbeat-bit').value),
        business_type: businessType
    };

    // 如果是布线业务，添加布线相关字段
    if (businessType === 'Wiring') {
        config.is_barcode_sender = document.getElementById('plc-is-barcode-sender').checked;
        config.wiring_db = parseInt(document.getElementById('plc-wiring-db').value);
        config.wiring_signal_byte = parseInt(document.getElementById('plc-wiring-signal-byte').value);
        config.wiring_signal_bit = parseInt(document.getElementById('plc-wiring-signal-bit').value);
        config.wiring_barcode_start = parseInt(document.getElementById('plc-wiring-barcode-start').value);
        config.wiring_barcode_len = parseInt(document.getElementById('plc-wiring-barcode-len').value);
        config.wiring_pokayoka_start = parseInt(document.getElementById('plc-wiring-pokayoka-start').value);
        config.wiring_pokayoka_len = parseInt(document.getElementById('plc-wiring-pokayoka-len').value);
        config.wiring_time_start = parseInt(document.getElementById('plc-wiring-time-start').value);
    } else {
        // 非布线业务，设置默认值
        config.is_barcode_sender = false;
        config.wiring_db = 0;
        config.wiring_signal_byte = 0;
        config.wiring_signal_bit = 0;
        config.wiring_barcode_start = 0;
        config.wiring_barcode_len = 0;
        config.wiring_pokayoka_start = 0;
        config.wiring_pokayoka_len = 0;
        config.wiring_time_start = 0;
    }

    if (!config.name || !config.ip) {
        showMessage('请填写名称和IP地址', 'warning');
        return;
    }

    try {
        await invoke('save_plc_config', { config });
        showMessage('保存成功', 'success');
        closeAllModals();
        await loadPlcConfigs();
    } catch (error) {
        showMessage('保存失败: ' + error, 'error');
    }
}

// 显示PLC配置对话框（更新以包含心跳字段）
function showPlcDialog(config = null) {
    const dialog = document.getElementById('plc-dialog');
    const title = document.getElementById('plc-dialog-title');

    if (config) {
        title.textContent = '编辑PLC配置';
        document.getElementById('plc-id').value = config.id;
        document.getElementById('plc-name').value = config.name;
        document.getElementById('plc-ip').value = config.ip;
        document.getElementById('plc-rack').value = config.rack;
        document.getElementById('plc-slot').value = config.slot;
        document.getElementById('plc-enabled').checked = config.enabled;
        document.getElementById('plc-heartbeat-db').value = config.heartbeat_db || 0;
        document.getElementById('plc-heartbeat-byte').value = config.heartbeat_byte || 0;
        document.getElementById('plc-heartbeat-bit').value = config.heartbeat_bit || 0;
        document.getElementById('plc-business-type').value = config.business_type || '';

        // 加载布线业务配置
        if (config.business_type === 'Wiring') {
            document.getElementById('plc-is-barcode-sender').checked = config.is_barcode_sender || false;
            document.getElementById('plc-wiring-db').value = config.wiring_db || 0;
            document.getElementById('plc-wiring-signal-byte').value = config.wiring_signal_byte || 0;
            document.getElementById('plc-wiring-signal-bit').value = config.wiring_signal_bit || 0;
            document.getElementById('plc-wiring-barcode-start').value = config.wiring_barcode_start || 0;
            document.getElementById('plc-wiring-barcode-len').value = config.wiring_barcode_len || 0;
            document.getElementById('plc-wiring-pokayoka-start').value = config.wiring_pokayoka_start || 0;
            document.getElementById('plc-wiring-pokayoka-len').value = config.wiring_pokayoka_len || 0;
            document.getElementById('plc-wiring-time-start').value = config.wiring_time_start || 0;
            document.getElementById('wiring-config-section').style.display = 'block';
        } else {
            document.getElementById('wiring-config-section').style.display = 'none';
        }
    } else {
        title.textContent = '添加PLC配置';
        document.getElementById('plc-id').value = '0';
        document.getElementById('plc-name').value = '';
        document.getElementById('plc-ip').value = '';
        document.getElementById('plc-rack').value = '0';
        document.getElementById('plc-slot').value = '1';
        document.getElementById('plc-enabled').checked = true;
        document.getElementById('plc-heartbeat-db').value = '0';
        document.getElementById('plc-heartbeat-byte').value = '0';
        document.getElementById('plc-heartbeat-bit').value = '0';
        document.getElementById('plc-business-type').value = '';
        document.getElementById('wiring-config-section').style.display = 'none';

        // 重置布线业务字段
        document.getElementById('plc-is-barcode-sender').checked = false;
        document.getElementById('plc-wiring-db').value = '0';
        document.getElementById('plc-wiring-signal-byte').value = '0';
        document.getElementById('plc-wiring-signal-bit').value = '0';
        document.getElementById('plc-wiring-barcode-start').value = '0';
        document.getElementById('plc-wiring-barcode-len').value = '0';
        document.getElementById('plc-wiring-pokayoka-start').value = '0';
        document.getElementById('plc-wiring-pokayoka-len').value = '0';
        document.getElementById('plc-wiring-time-start').value = '0';
    }

    dialog.classList.add('active');
}

// 暴露函数到全局作用域
window.closeDisconnectAlert = closeDisconnectAlert;
window.connectPlc = connectPlc;
window.disconnectPlc = disconnectPlc;
window.connectSqlServer = connectSqlServer;
window.disconnectSqlServer = disconnectSqlServer;
window.editPlcConfig = editPlcConfig;
window.deletePlcConfig = deletePlcConfig;
window.editSqlServerConfig = editSqlServerConfig;
window.deleteSqlServerConfig = deleteSqlServerConfig;
window.goToFirstPage = goToFirstPage;
window.goToPrevPage = goToPrevPage;
window.goToNextPage = goToNextPage;
window.goToLastPage = goToLastPage;

// ==================== 业务处理器管理 ====================

// 为已连接的PLC启动业务处理器（当SQL Server连接后调用）
async function startBusinessHandlersForConnectedPlcs(sqlServerId) {
    try {
        // 获取所有PLC配置
        const plcConfigs = await invoke('get_plc_configs');

        // 获取连接状态
        const status = await invoke('get_connection_status');

        // 遍历所有配置了业务类型的PLC
        for (const plcConfig of plcConfigs) {
            if (!plcConfig.business_type) {
                continue; // 跳过没有配置业务类型的PLC
            }

            // 检查PLC是否已连接
            const plcStatus = status.plc_statuses.find(s => s[0] === plcConfig.id);
            if (!plcStatus || plcStatus[2] !== 'Connected') {
                continue; // 跳过未连接的PLC
            }

            // 启动业务处理器
            const handlerConfig = {
                id: plcConfig.id,
                name: `${plcConfig.name}-业务处理器`,
                plc_id: plcConfig.id,
                sqlserver_id: sqlServerId,
                poll_interval_ms: 1000
            };

            try {
                const result = await invoke('start_business_handler', { config: handlerConfig });
                console.log(`业务处理器已启动（SQL Server连接后）: ${result}`);
                showMessage(`业务处理器已启动: ${plcConfig.name}`, 'success');
            } catch (error) {
                console.error(`启动业务处理器失败: ${error}`);
            }
        }
    } catch (error) {
        console.error('启动业务处理器时出错:', error);
    }
}

// 自动启动业务处理器
async function autoStartBusinessHandler(plcId) {
    try {
        // 获取PLC配置
        const configs = await invoke('get_plc_configs');
        const plcConfig = configs.find(c => c.id === plcId);

        // 检查是否配置了业务类型
        if (!plcConfig || !plcConfig.business_type) {
            console.log(`PLC ${plcId} 未配置业务类型，跳过启动业务处理器`);
            return;
        }

        // 获取所有SQL Server配置，找到第一个启用的
        const sqlServerConfigs = await invoke('get_sqlserver_configs');
        const enabledSqlServer = sqlServerConfigs.find(c => c.enabled);

        if (!enabledSqlServer) {
            console.warn('没有启用的SQL Server配置，无法启动业务处理器');
            return;
        }

        // 检查SQL Server是否已连接
        const status = await invoke('get_connection_status');
        const sqlServerStatus = status.sqlserver_statuses.find(s => s[0] === enabledSqlServer.id);
        if (!sqlServerStatus || sqlServerStatus[2] !== 'Connected') {
            console.warn(`SQL Server ${enabledSqlServer.id} 未连接，无法启动业务处理器`);
            return;
        }

        // 启动业务处理器
        const handlerConfig = {
            id: plcId,  // 使用PLC ID作为处理器ID
            name: `${plcConfig.name}-业务处理器`,
            plc_id: plcId,
            sqlserver_id: enabledSqlServer.id,
            poll_interval_ms: 1000  // 1秒轮询一次
        };

        const result = await invoke('start_business_handler', { config: handlerConfig });
        console.log(`业务处理器已启动: ${result}`);
        showMessage(`业务处理器已启动: ${plcConfig.name}`, 'success');
    } catch (error) {
        console.error('启动业务处理器失败:', error);
        // 不显示错误消息给用户，因为这是自动操作
    }
}

// 停止业务处理器
async function stopBusinessHandler(plcId) {
    try {
        // 使用PLC ID作为处理器ID
        await invoke('stop_business_handler', { id: plcId });
        console.log(`业务处理器已停止: ${plcId}`);
    } catch (error) {
        // 忽略错误（可能处理器本来就没有运行）
        console.log(`停止业务处理器失败（可能未运行）: ${error}`);
    }
}

