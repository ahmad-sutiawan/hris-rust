import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/network/api_client.dart';
import '../models/employee_models.dart';

class EmployeeRepository {
  final Dio _dio;
  EmployeeRepository(this._dio);

  Future<List<DepartmentItem>> fetchDepartments() async {
    try {
      final resp = await _dio.get('/api/v1/employees/departments');
      return (resp.data as List<dynamic>)
          .map((e) => DepartmentItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<List<EmployeeDirectoryItem>> fetchEmployees({
    String? search,
    String? departmentId,
    int page = 1,
  }) async {
    try {
      final resp = await _dio.get(
        '/api/v1/employees',
        queryParameters: {
          if (search != null && search.trim().isNotEmpty) 'search': search.trim(),
          if (departmentId != null && departmentId.isNotEmpty)
            'department_id': departmentId,
          'page': page,
          'per_page': 50,
        },
      );
      final data = resp.data as Map<String, dynamic>;
      return (data['items'] as List<dynamic>)
          .map((e) => EmployeeDirectoryItem.fromJson(e as Map<String, dynamic>))
          .toList();
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }

  Future<EmployeePublicDetail> fetchEmployeeDetail(String id) async {
    try {
      final resp = await _dio.get('/api/v1/employees/$id');
      return EmployeePublicDetail.fromJson(resp.data as Map<String, dynamic>);
    } on DioException catch (e) {
      throw ApiException.fromDioError(e);
    }
  }
}

final employeeRepositoryProvider = Provider<EmployeeRepository>((ref) {
  return EmployeeRepository(ref.watch(dioProvider));
});

final departmentsProvider = FutureProvider<List<DepartmentItem>>((ref) async {
  return ref.watch(employeeRepositoryProvider).fetchDepartments();
});

final employeeSearchQueryProvider = StateProvider<String>((ref) => '');
final selectedDepartmentIdProvider = StateProvider<String?>((ref) => null);

final employeeDirectoryProvider =
    FutureProvider<List<EmployeeDirectoryItem>>((ref) async {
  final search = ref.watch(employeeSearchQueryProvider);
  final deptId = ref.watch(selectedDepartmentIdProvider);
  return ref
      .watch(employeeRepositoryProvider)
      .fetchEmployees(search: search, departmentId: deptId);
});

final employeeDetailProvider =
    FutureProvider.family<EmployeePublicDetail, String>((ref, id) async {
  return ref.watch(employeeRepositoryProvider).fetchEmployeeDetail(id);
});
